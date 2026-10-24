"""Measured release acceptance with a separate Python constraint replay.

No map, weather or other network API is contacted.
"""
import argparse
import datetime as dt
import hashlib
import json
import math
import platform
import subprocess
import time
from collections import Counter
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
EPS=1e-4

# Proven by the retained exhaustive oracle or the line-metric lower bounds.
# These are intentionally small synthetic fixtures, not industry benchmarks.
EXPECTED={
    "capacity-infeasible":(2,6000.),"capacity":(3,8000.),
    "multiplewindows":(3,20000.),"ten-stops":(10,20000.),
    "timewindow-infeasible":(0,0.),"capacity-infeasible-ten":(9,20000.),
    "capacity-ten":(10,30000.),"multiplewindows-ten":(10,20000.),
    "timewindow-infeasible-ten":(9,18000.),
}

def close(a,b):
    assert math.isfinite(a) and math.isfinite(b) and abs(a-b)<=EPS,(a,b)

def independent_check(p,s):
    driver=p.get("driver_policy") or {}
    if p.get("transfers") or driver.get("drivers") or driver.get("assignments") or any(j.get("cargo_exposure") is not None for j in p["jobs"]):
        raise ValueError("legacy Python replay does not support driver, cargo exposure or synchronized transfer constraints; use the Rust independent verifier")
    # This legacy replay predates named cargo occupancy and refrigeration. Rust
    # has an independent cargo replay; never certify rich cargo by ignoring it.
    policy=p.get("cargo_policy") or {}
    if policy.get("classes") or policy.get("incompatible_pairs") or any(j.get("cargo") is not None for j in p["jobs"]) or any(v.get("cargo") is not None for v in p["vehicles"]):
        raise ValueError("legacy Python replay does not support cargo constraints; use the Rust independent verifier")
    vehicles={v["id"]:v for v in p["vehicles"]};jobs={j["id"]:j for j in p["jobs"]}
    job_indices={j["id"]:i for i,j in enumerate(p["jobs"])}
    stations={x["id"]:x for x in p.get("fuel_stations",[])}
    seats=p["resources"].index("seats") if "seats" in p["resources"] else None
    def passenger(j):
        return seats is not None and ((j.get("initial_load") or [0.]*len(p["resources"]))[seats]>0 or any(abs(a["load_change"][seats])>EPS for a in j["activities"]))
    def base(a,b):
        if p["travel"]["kind"]=="matrix":return p["travel"]["distances_m"][a][b],p["travel"]["durations_s"][a][b]
        points=p["travel"]["coordinates_m"];distance=math.dist(points[a],points[b])
        step=p["travel"].get("distance_rounding_m")
        if step is not None:distance=math.floor(distance/step+0.5)*step
        return distance,distance/p["travel"]["speed_mps"]
    def leg(a,b,ready,v,load):
        dist,duration=base(a,b);assert dist is not None and duration is not None
        if a==b:return ready,0.,0.,0.
        conditions=[c for c in p.get("conditions",[]) if c.get("arc") is None or c["arc"]==[a,b]]
        f=v.get("fuel") or {};rate=(f.get("litres_per_km",0.)+sum(x*y for x,y in zip(f.get("load_litres_per_km_per_unit",[]),load)))/1000
        depart=ready
        for _ in range(len(conditions)+2):
            remaining=duration;now=depart;burn=0.;blocked=None
            for _ in range(2*len(conditions)+3):
                active=[c for c in conditions if c["start_s"]<=now+1e-6 and now<c["end_s"]-1e-6]
                blocked=max((c["end_s"] for c in active if c.get("closed",False)),default=None)
                if blocked is not None:break
                multiplier=math.prod(c.get("duration_multiplier",1.) for c in active)
                fuel_multiplier=math.prod(c.get("fuel_multiplier",1.) for c in active)
                boundary=min((x for c in conditions for x in [c["start_s"],c["end_s"]] if x>now+1e-6),default=math.inf)
                segment=min(remaining*multiplier,boundary-now);progress=segment/multiplier
                burn+=dist*(progress/duration if duration else 1.)*rate*fuel_multiplier
                remaining-=progress;now+=segment
                if remaining<=1e-6:break
            if blocked is None:
                assert remaining<=1e-6
                return now,dist,burn+(depart-ready)*f.get("idle_litres_per_hour",0.)/3600,depart-ready
            depart=blocked
        raise AssertionError("closure traversal did not terminate")
    all_seen=set();assigned=set();used_vehicles=set();totals=[0.,0.,0.,0.]
    for route in s["routes"]:
        v=vehicles[route["vehicle_id"]];assert v["id"] not in used_vehicles;used_vehicles.add(v["id"])
        visits=route["visits"];assert visits[0]["kind"]=="start" and visits[-1]["kind"]=="end"
        assert visits[0]["location"]==v["start"] and visits[-1]["location"]==v["end"]
        refs=route["stops"];member_idxs={x["job"] for x in refs};members={p["jobs"][j]["id"] for j in member_idxs}
        assert assigned.isdisjoint(members);assigned.update(members)
        load=[sum((jobs[j].get("initial_load") or [0.]*len(p["resources"]))[d] for j in members) for d in range(len(p["resources"]))]
        own={j:list(jobs[j].get("initial_load") or [0.]*len(load)) for j in members}
        groups=Counter()
        for j in members:
            job=jobs[j];assert job.get("allowed_vehicle_ids") is None or v["id"] in job["allowed_vehicle_ids"]
            assert v["id"] not in job.get("forbidden_vehicle_ids",[])
            assert set(job.get("required_skills",[]))<=set(v.get("skills",[]))
            if passenger(job):
                g=job.get("passenger_group") or "unspecified";assert g in v.get("allowed_passenger_groups",["male","female","unspecified"]);groups[g]+=own[j][seats]
        def capacity():
            assert all(-EPS<=a<=b+EPS for a,b in zip(load,v["capacity"]))
            if v.get("no_mixed_passengers"):assert sum(q>EPS for q in groups.values())<=1
        capacity();f=v.get("fuel");fuel=f["initial_l"] if f else None;burn_total=0.;added_total=0.;distance=0.;sequence=[];places=set();activity_times={}
        for idx,visit in enumerate(visits):
            if idx:
                previous=visits[idx-1];arrival,d,burn,wait=leg(previous["location"],visit["location"],previous["departure_s"],v,load)
                close(arrival,visit["arrival_s"]);close(d,visit["distance_from_previous_m"]);close(wait,visit["closure_wait_from_previous_s"]);distance+=d
                close(arrival-previous["departure_s"]-wait,visit["driving_from_previous_s"])
                if f:fuel-=burn;burn_total+=burn;assert fuel+EPS>=f["reserve_l"]
            assert visit["arrival_s"]<=visit["service_start_s"]+EPS<=visit["departure_s"]+2*EPS
            assert v["shift"]["start_s"]-EPS<=visit["arrival_s"]<=visit["departure_s"]<=v["shift"]["end_s"]+EPS
            if visit["kind"]=="activity":
                j=visit["job_id"];job=jobs[j];aidx=next(i for i,a in enumerate(job["activities"]) if a["id"]==visit["activity_id"]);a=job["activities"][aidx]
                key=(j,aidx);assert key not in all_seen
                edges=job.get("precedence")
                if edges is None:edges=[[i,k] for i,x in enumerate(job["activities"]) if x["kind"]=="pickup" for k,y in enumerate(job["activities"]) if y["kind"]=="delivery"]
                assert all((j,pred) in all_seen for pred,succ in edges if succ==aidx);all_seen.add(key)
                place=a["places"][visit["place_index"]];assert place["location"]==visit["location"]
                assert place.get("allowed_vehicle_ids") is None or v["id"] in place["allowed_vehicle_ids"]
                assert any(w["start_s"]-EPS<=visit["service_start_s"]<=w["end_s"]+EPS for w in place["windows"])
                close(visit["departure_s"]-visit["service_start_s"],place.get("service_s",0.))
                for d,delta in enumerate(a["load_change"]):load[d]+=delta;own[j][d]+=delta;assert own[j][d]>=-EPS
                if passenger(job):groups[job.get("passenger_group") or "unspecified"]+=a["load_change"][seats]
                capacity();sequence.append({"job":job_indices[j],"activity":aidx});places.add(visit["location"])
                activity_times[(j,aidx)]=(visit["service_start_s"],visit["departure_s"])
                if f:burn=(visit["departure_s"]-visit["arrival_s"])*f.get("idle_litres_per_hour",0.)/3600;fuel-=burn;burn_total+=burn
            elif visit["kind"]=="refuel":
                assert f is not None;station=stations[visit["station_id"]];assert station["location"]==visit["location"]
                assert station.get("allowed_vehicle_ids") is None or v["id"] in station["allowed_vehicle_ids"]
                assert any(w["start_s"]-EPS<=visit["service_start_s"] and visit["departure_s"]<=w["end_s"]+EPS for w in station["windows"])
                burn=(visit["service_start_s"]-visit["arrival_s"])*f.get("idle_litres_per_hour",0.)/3600;fuel-=burn;burn_total+=burn
                added=f["tank_l"]-fuel;close(added,visit["fuel_added_l"]);close(visit["departure_s"]-visit["service_start_s"],station.get("setup_s",0.)+added/station["litres_per_second"]);fuel=f["tank_l"];added_total+=added
            if f:close(fuel,visit["fuel_after_l"]);assert fuel+EPS>=f["reserve_l"]
            assert all(abs(a-b)<=EPS for a,b in zip(load,visit["load_after"]))
        assert sequence==refs;assert all(abs(x)<=EPS for x in load)
        for j in members:assert all((j,i) in all_seen for i in range(len(jobs[j]["activities"])))
        for j in members:
            job=jobs[j]
            if job.get("max_ride_time_s") is not None:
                pickup=next(i for i,a in enumerate(job["activities"]) if a["kind"]=="pickup")
                drop=next(i for i,a in enumerate(job["activities"]) if a["kind"]=="delivery")
                ride=activity_times[(j,drop)][0]-activity_times[(j,pickup)][1]
                assert -EPS<=ride<=job["max_ride_time_s"]+EPS
        duration=visits[-1]["departure_s"]-visits[0]["departure_s"]
        assert v.get("max_stops") is None or len(refs)<=v["max_stops"]
        assert v.get("max_places") is None or len(places)<=v["max_places"]
        assert v.get("max_distance_m") is None or distance<=v["max_distance_m"]+EPS
        assert v.get("max_route_duration_s") is None or duration<=v["max_route_duration_s"]+EPS
        o=p.get("objective",{});cost=distance*o.get("per_distance_m",1.)+duration*o.get("per_duration_s",0.)+burn_total*o.get("per_fuel_l",0.)+o.get("per_vehicle",0.)
        for a,b in zip([distance,duration,burn_total,added_total,cost],[route["distance_m"],route["duration_s"],route["fuel_used_l"],route["fuel_added_l"],route["objective_cost"]]):close(a,b)
        totals=[a+b for a,b in zip(totals,[distance,duration,burn_total,cost])]
    unassigned=[j["job_id"] for j in s["unassigned"]];assert len(set(unassigned))==len(unassigned);assert assigned.isdisjoint(unassigned);assert assigned|set(unassigned)==set(jobs)
    for a,b in zip(totals,[s["total_distance_m"],s["total_duration_s"],s["total_fuel_used_l"],s["objective_cost"]]):close(a,b)
    close(sum(jobs[j].get("priority",1) for j in unassigned),s["unassigned_priority"])
    assert s["status"]==("partial_feasible" if unassigned else "complete_feasible")
    assert s["dispatchable"]==(not unassigned or p.get("config",{}).get("allow_partial",True))
    return {"valid":True,"served_jobs":len(assigned),"unassigned_jobs":len(unassigned),"used_vehicles":len(used_vehicles),"served_activities":len(all_seen)}

def run_case(binary,problem_path,output):
    p=json.loads(problem_path.read_text());solution=output/(problem_path.stem+".solution.json")
    started=time.monotonic();result=subprocess.run([str(binary),"solve",str(problem_path),str(solution)],capture_output=True,text=True,timeout=p.get("config",{}).get("time_limit_ms",5000)/1000+30)
    wall=time.monotonic()-started
    if result.returncode:raise RuntimeError(result.stderr)
    s=json.loads(solution.read_text());validation=independent_check(p,s)
    verify_run=subprocess.run([str(binary),"validate",str(problem_path),str(solution)],capture_output=True,text=True,timeout=30)
    assert verify_run.returncode==0,verify_run.stderr
    if problem_path.stem in EXPECTED:
        coverage,distance=EXPECTED[problem_path.stem]
        assert validation["served_jobs"]==coverage
        close(s["total_distance_m"],distance)
    return {"name":problem_path.stem,"fleet":len(p["vehicles"]),"jobs":len(p["jobs"]),"activities":sum(len(j["activities"]) for j in p["jobs"]),"wall_s":wall,"status":s["status"],"distance_m":s["total_distance_m"],"statistics":s["statistics"],"validation":validation,"input_sha256":hashlib.sha256(problem_path.read_bytes()).hexdigest(),"output_sha256":hashlib.sha256(solution.read_bytes()).hexdigest()}

if __name__=="__main__":
    parser=argparse.ArgumentParser();parser.add_argument("--binary",type=Path,default=ROOT/"bin/routeforge");parser.add_argument("--skip-scale",action="store_true");args=parser.parse_args()
    output=ROOT/"benchmark-output";output.mkdir(exist_ok=True)
    cases=[]
    for fixture in sorted((ROOT/"tests/fixtures/acceptance").glob("*.json")):
        cases.append(run_case(args.binary,fixture,output));print(json.dumps(cases[-1]),flush=True)
    for name in ["quickstart","rich-bus"]+([] if args.skip_scale else ["scale-160-vehicles-1200-deliveries","scale-160-vehicles-2400-pickup-drop-stops"]):
        cases.append(run_case(args.binary,ROOT/"examples"/(name+".json"),output));print(json.dumps(cases[-1]),flush=True)
    report={"generated_at":dt.datetime.now(dt.timezone.utc).isoformat(),"hardware":platform.uname()._asdict(),"binary_sha256":hashlib.sha256(args.binary.read_bytes()).hexdigest(),"cases":cases,"limits":"Synthetic matrices/coordinates and explicit condition profiles; not live provider, production acceptance or general optimality proof."}
    (output/"acceptance.json").write_text(json.dumps(report,indent=2))
