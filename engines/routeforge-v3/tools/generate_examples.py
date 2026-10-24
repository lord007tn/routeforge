import json
import random
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]

def place(location, start=0, end=21600, service=20):
    return {"location":location,"service_s":service,"windows":[{"start_s":start,"end_s":end}]}

def generate_scale(jobs_count=1200, vehicles_count=160, paired=True):
    rng=random.Random(42)
    zones=40
    points=[]
    for z in range(zones):
        points.append([(z%8)*20000.,(z//8)*20000.])
    vehicles=[]
    for i in range(vehicles_count):
        zone=i%zones
        # Each zone has male-only, female-only and two flexible buses.
        group=i//zones
        allowed=["male"] if group==0 else ["female"] if group==1 else ["male","female","unspecified"]
        vehicles.append({"id":f"bus-{i:03}","start":zone,"end":zone,"capacity":[20. if paired else 10.,1000.],
                         "shift":{"start_s":0.,"end_s":21600.},"allowed_passenger_groups":allowed,
                         "no_mixed_passengers":group>=2,"max_stops":40 if paired else 10,"max_places":40,
                         "fuel":{"tank_l":120.,"initial_l":80.,"reserve_l":10.,"litres_per_km":0.15}})
    jobs=[]
    for i in range(jobs_count):
        zone=i%zones;center=points[zone];pick=len(points)
        points.append([center[0]+rng.uniform(-2000,2000),center[1]+rng.uniform(-2000,2000)])
        if paired:
            drop=len(points);points.append([center[0]+rng.uniform(-2000,2000),center[1]+rng.uniform(-2000,2000)])
            activities=[{"id":"pickup","kind":"pickup","load_change":[1.,5.],"places":[place(pick)]},
                        {"id":"drop","kind":"delivery","load_change":[-1.,-5.],"places":[place(drop)]}]
            initial=[]
        else:
            activities=[{"id":"delivery","kind":"delivery","load_change":[-1.,-5.],"places":[place(pick)]}]
            initial=[1.,5.]
        jobs.append({"id":f"request-{i:04}","passenger_group":"male" if (i//zones)%2==0 else "female",
                     "initial_load":initial,"activities":activities})
    return {"schema_version":1,"locations":[f"synthetic-{i}" for i in range(len(points))],
            "resources":["seats","weight_kg"],"travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":12.},
            "vehicles":vehicles,"jobs":jobs,"conditions":[
                {"kind":"traffic","start_s":0.,"end_s":3600.,"duration_multiplier":1.25,"source":"synthetic benchmark rush period"},
                {"kind":"weather","start_s":1800.,"end_s":7200.,"duration_multiplier":1.1,"fuel_multiplier":1.05,"source":"synthetic benchmark weather"}],
            "config":{"time_limit_ms":10000,"max_iterations":1000,"parallelism":4,"regret_batch":4,"insertion_beam":12,"candidate_vehicles":8,"insertion_positions":10},
            "provenance":{"matrix_source":"synthetic planar benchmark","traffic_source":"synthetic","weather_source":"synthetic","valid_until_s":21600.,"require_horizon_coverage":True}}

def rich_demo():
    points=[[i*1000.,0.] for i in range(11)]
    vehicle={"id":"flex-bus","start":0,"end":10,"capacity":[3.,200.],"shift":{"start_s":0.,"end_s":7200.},
             "no_mixed_passengers":True,"max_stops":12,"max_places":10,
             "fuel":{"tank_l":2.,"initial_l":1.3,"reserve_l":0.2,"litres_per_km":0.2}}
    female={**vehicle,"id":"female-bus","allowed_passenger_groups":["female"],"end":0}
    jobs=[]
    for idx,(group,pick,drop) in enumerate([("male",1,4),("female",2,6),("female",3,7)]):
        jobs.append({"id":f"ride-{idx}","passenger_group":group,"activities":[
            {"id":"pickup","kind":"pickup","load_change":[1.,10.],"places":[place(pick,0,3600)]},
            {"id":"drop","kind":"delivery","load_change":[-1.,-10.],"places":[{**place(drop,0,7200),"windows":[{"start_s":0.,"end_s":200.},{"start_s":600.,"end_s":7200.}]}]}]})
    jobs.append({"id":"too-large","initial_load":[4.,0.],"passenger_group":"female","activities":[{"id":"delivery","kind":"delivery","load_change":[-4.,0.],"places":[place(5)]}]})
    return {"locations":[f"point-{i}" for i in range(len(points))],"resources":["seats","weight_kg"],
            "travel":{"kind":"synthetic_euclidean","coordinates_m":points,"speed_mps":10.},"vehicles":[vehicle,female],"jobs":jobs,
            "fuel_stations":[{"id":"station","location":5,"windows":[{"start_s":0.,"end_s":7200.}],"setup_s":20.,"litres_per_second":0.1}],
            "conditions":[{"kind":"traffic","start_s":0.,"end_s":600.,"duration_multiplier":1.5,"source":"demonstration"},
                          {"kind":"weather","start_s":300.,"end_s":1200.,"arc":[3,4],"closed":True,"source":"demonstration closure"}],
            "config":{"time_limit_ms":2000,"max_iterations":200,"parallelism":2},
            "provenance":{"matrix_source":"synthetic planar demonstration","traffic_source":"synthetic","weather_source":"synthetic"}}

def quickstart():
    return {"schema_version":1,"locations":["depot","pickup","drop"],"resources":["seats","weight_kg"],
            "travel":{"kind":"matrix","distances_m":[[0,1000,2500],[1100,0,1500],[2400,1600,0]],
                      "durations_s":[[0,100,250],[110,0,150],[240,160,0]]},
            "vehicles":[{"id":"female-bus","start":0,"end":0,"shift":{"start_s":0,"end_s":7200},
                         "capacity":[20,1000],"allowed_passenger_groups":["female"],"no_mixed_passengers":True,
                         "fuel":{"tank_l":60,"initial_l":40,"reserve_l":5,"litres_per_km":0.2},"max_stops":30}],
            "jobs":[{"id":"group-A","passenger_group":"female","activities":[
                {"id":"board","kind":"pickup","load_change":[3,30],"places":[place(1,300,900,30)]},
                {"id":"alight","kind":"delivery","load_change":[-3,-30],"places":[
                    {"location":2,"service_s":30,"windows":[{"start_s":0,"end_s":100},{"start_s":600,"end_s":1800}]}]}]}],
            "conditions":[{"kind":"traffic","start_s":0,"end_s":600,"duration_multiplier":1.25,"source":"synthetic example"}],
            "config":{"time_limit_ms":1000,"max_iterations":100,"allow_partial":False},
            "provenance":{"matrix_source":"synthetic directed matrix demonstration","traffic_source":"synthetic example"}}

if __name__=="__main__":
    dest=ROOT/"examples";dest.mkdir(exist_ok=True)
    for name,p in [("quickstart",quickstart()),("rich-bus",rich_demo()),("scale-160-vehicles-1200-deliveries",generate_scale(paired=False)),("scale-160-vehicles-2400-pickup-drop-stops",generate_scale())]:
        (dest/f"{name}.json").write_text(json.dumps(p,indent=2))
        print(name,len(p["vehicles"]),sum(len(j["activities"]) for j in p["jobs"]))
