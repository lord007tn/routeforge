"""Convert a saved Open-Meteo hourly JSON snapshot to explicit routing conditions.

No HTTP requests or paid APIs. Coefficients are operational policy inputs,
not an empirically calibrated claim about weather/fuel physics. A single
location forecast is global unless --arc is provided; corridor modelling
requires multiple spatial snapshots supplied by the caller.
"""
import argparse
import datetime as dt
import json
import math
from pathlib import Path

def convert(snapshot, origin_epoch_s, rain_slowdown_per_mm, wind_limit_mps, fuel_multiplier, arc=None):
    hourly=snapshot["hourly"];units=snapshot["hourly_units"]
    if snapshot.get("utc_offset_seconds",0)!=0:
        raise ValueError("request a UTC snapshot (timezone=GMT) for unambiguous routing times")
    if units.get("precipitation")!="mm":raise ValueError("precipitation must be millimetres")
    wind_unit=units.get("wind_speed_10m")
    if wind_unit not in ("km/h","m/s"):raise ValueError("unsupported wind unit")
    times=hourly["time"];rain=hourly["precipitation"];wind=hourly["wind_speed_10m"]
    if not(len(times)==len(rain)==len(wind)) or len(times)<2:raise ValueError("incomplete hourly arrays")
    if not all(math.isfinite(x) for x in (origin_epoch_s,rain_slowdown_per_mm,wind_limit_mps,fuel_multiplier)) or rain_slowdown_per_mm<0 or wind_limit_mps<=0 or fuel_multiplier<1:raise ValueError("invalid policy parameters")
    if arc is not None and (len(arc)!=2 or any(type(x) is not int or x<0 for x in arc)):
        raise ValueError("arc must contain two nonnegative location indices")
    epochs=[]
    for t in times:
        if isinstance(t,(int,float)):epochs.append(float(t))
        else:
            parsed=dt.datetime.fromisoformat(t.replace("Z","+00:00"))
            if parsed.tzinfo is None:parsed=parsed.replace(tzinfo=dt.timezone.utc)
            epochs.append(parsed.timestamp())
    if not all(math.isfinite(x) for x in epochs):raise ValueError("invalid forecast timestamp")
    if any(abs((b-a)-3600.)>0.1 for a,b in zip(epochs,epochs[1:])):
        raise ValueError("hourly precipitation needs consecutive 3600-second timestamps")
    output=[]
    for i in range(len(times)-1):
        start,end=epochs[i]-origin_epoch_s,epochs[i+1]-origin_epoch_s
        if end<=0:continue
        # Open-Meteo precipitation is the preceding-hour sum at the END
        # timestamp. Wind is instantaneous; endpoint maximum is a stated policy.
        if rain[i+1] is None or wind[i] is None or wind[i+1] is None:raise ValueError("missing forecast values cannot be treated as clear weather")
        rain_mm=float(rain[i+1]);wind_pair=[float(wind[i]),float(wind[i+1])]
        if any(not math.isfinite(x) or x<0 for x in [rain_mm,*wind_pair]):raise ValueError("invalid forecast value")
        speed=max(wind_pair)/(3.6 if wind_unit=="km/h" else 1.)
        output.append({"kind":"weather","start_s":max(0.,start),"end_s":end,"arc":arc,
                       "duration_multiplier":1.+rain_mm*rain_slowdown_per_mm,
                       "fuel_multiplier":fuel_multiplier,"closed":speed>=wind_limit_mps,
                       "source":"caller-supplied Open-Meteo-format snapshot and explicit weather policy"})
    if not output:raise ValueError("forecast ends at or before the routing origin")
    return {"conditions":output,"provenance":{"weather_source":"caller-supplied Open-Meteo-format saved snapshot",
            "valid_until_s":epochs[-1]-origin_epoch_s,"require_horizon_coverage":True},
            "notes":"Multipliers/closure thresholds are caller policy, not validated physical predictions. Last interval is intentionally omitted without a following timestamp."}

if __name__=="__main__":
    a=argparse.ArgumentParser(description=__doc__);a.add_argument("snapshot",type=Path);a.add_argument("output",type=Path)
    a.add_argument("--origin-epoch-s",type=float,required=True);a.add_argument("--rain-slowdown-per-mm",type=float,required=True)
    a.add_argument("--wind-limit-mps",type=float,required=True);a.add_argument("--fuel-multiplier",type=float,default=1.)
    a.add_argument("--arc",type=int,nargs=2)
    args=a.parse_args();args.output.write_text(json.dumps(convert(json.loads(args.snapshot.read_text()),args.origin_epoch_s,args.rain_slowdown_per_mm,args.wind_limit_mps,args.fuel_multiplier,args.arc),indent=2))
