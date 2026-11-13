use routeforge::{
    Problem, ReplanRequest, ReplanResult, Solution, replan, solve, solve_seeded, verify,
    verify_replan,
};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, BufRead, Read, Write},
    process::ExitCode,
};
type Error = (u8, serde_json::Value);
fn failure(kind: &str, errors: Vec<String>) -> Error {
    (2, serde_json::json!({"error":kind,"details":errors}))
}
fn read<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, Error> {
    let mut file = fs::File::open(path).map_err(|e| failure("read_failed", vec![e.to_string()]))?;
    let size = file
        .metadata()
        .map_err(|e| failure("read_failed", vec![e.to_string()]))?
        .len();
    if size >= 64 * 1024 * 1024 {
        serde_json::from_reader(io::BufReader::with_capacity(1024 * 1024, file))
            .map_err(|e| failure("invalid_input", vec![e.to_string()]))
    } else {
        let mut bytes = Vec::with_capacity(size as usize);
        file.read_to_end(&mut bytes)
            .map_err(|e| failure("read_failed", vec![e.to_string()]))?;
        serde_json::from_slice(&bytes).map_err(|e| failure("invalid_input", vec![e.to_string()]))
    }
}
fn emit<T: serde::Serialize>(value: &T, path: Option<&String>) -> Result<(), Error> {
    let encode = |e: serde_json::Error| {
        failure(
            if e.is_io() {
                "write_failed"
            } else {
                "encode_failed"
            },
            vec![e.to_string()],
        )
    };
    if let Some(path) = path {
        let temp = format!("{path}.tmp-{}", std::process::id());
        let file =
            fs::File::create(&temp).map_err(|e| failure("write_failed", vec![e.to_string()]))?;
        let mut writer = io::BufWriter::with_capacity(1024 * 1024, file);
        serde_json::to_writer_pretty(&mut writer, value).map_err(encode)?;
        writer
            .flush()
            .map_err(|e| failure("write_failed", vec![e.to_string()]))?;
        drop(writer);
        fs::rename(&temp, path).map_err(|e| failure("publish_failed", vec![e.to_string()]))?;
    } else {
        let mut writer = io::BufWriter::new(io::stdout().lock());
        serde_json::to_writer_pretty(&mut writer, value).map_err(encode)?;
        writer
            .flush()
            .map_err(|e| failure("write_failed", vec![e.to_string()]))?;
    }
    Ok(())
}
fn stream() -> Result<(), Error> {
    let mut session = routeforge::session::Session::default();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|e| failure("read_failed", vec![e.to_string()]))?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<routeforge::session::Command>(&line) {
            Ok(command) => match session.apply(command) {
                Ok(value) => value,
                Err(errors) => {
                    serde_json::json!({"error":"rejected_event","details":errors,"revision":session.revision(),
                        "plan_current":session.plan_current(),"unapplied_revision":session.unapplied_revision()})
                }
            },
            Err(e) => {
                serde_json::json!({"error":"invalid_command","details":[e.to_string()],"revision":session.revision()})
            }
        };
        serde_json::to_writer(&mut stdout, &reply)
            .map_err(|e| failure("write_failed", vec![e.to_string()]))?;
        writeln!(&mut stdout)
            .and_then(|_| stdout.flush())
            .map_err(|e| failure("write_failed", vec![e.to_string()]))?;
    }
    Ok(())
}
fn run() -> Result<(), Error> {
    let args: Vec<_> = env::args().collect();
    if args.get(1).is_some_and(|s| s == "--version") {
        println!("routeforge {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.get(1).is_some_and(|s| s == "stream") {
        return stream();
    }
    let arg = |i| {
        args.get(i).ok_or_else(||failure("usage",vec![
        "routeforge solve problem.json [solution.json] | improve problem.json previous.json [solution.json] | validate problem.json solution.json | validate-summary problem.json solution.json | replan request.json [result.json] | validate-replan request.json result.json | stream".into()
    ]))
    };
    match arg(1)?.as_str() {
        "solve" => emit(
            &solve(&read::<Problem>(arg(2)?)?).map_err(|e| failure("solve_failed", e))?,
            args.get(3),
        ),
        "improve" => {
            let p: Problem = read(arg(2)?)?;
            let prior: Solution = read(arg(3)?)?;
            emit(
                &solve_seeded(&p, Some(&prior)).map_err(|e| failure("solve_failed", e))?,
                args.get(4),
            )
        }
        "validate" | "validate-summary" => {
            let p: Problem = read(arg(2)?)?;
            let solution: Solution = read(arg(3)?)?;
            verify(&p, &solution)
                .map_err(|e| (1, serde_json::json!({"valid":false,"errors":e})))?;
            if arg(1)? == "validate-summary" {
                let used: HashSet<_> = solution
                    .routes
                    .iter()
                    .filter(|r| !r.stops.is_empty())
                    .map(|r| r.vehicle_id.as_str())
                    .collect();
                let seats = p.seat_dimension();
                let passengers = p
                    .vehicles
                    .iter()
                    .filter(|v| {
                        used.contains(v.id.as_str()) && seats.is_some_and(|d| v.capacity[d] > 0.)
                    })
                    .count();
                let hybrid = p
                    .vehicles
                    .iter()
                    .filter(|v| {
                        used.contains(v.id.as_str())
                            && seats.is_some_and(|d| v.capacity[d] > 0.)
                            && v.capacity
                                .iter()
                                .enumerate()
                                .any(|(d, &q)| Some(d) != seats && q > 0.)
                    })
                    .count();
                println!(
                    "{}",
                    serde_json::json!({"valid":true,"served_jobs":p.jobs.len()-solution.unassigned.len(),
                    "unassigned":solution.unassigned.len(),"dispatchable":solution.dispatchable,
                    "used_trucks":used.len(),"used_cargo_trucks":used.len()-passengers,
                    "used_passenger_vehicles":passengers,"used_hybrid_vehicles":hybrid,
                    "served_activities":solution.routes.iter().map(|r|r.stops.len()).sum::<usize>(),
                    "solver_elapsed_ms":solution.statistics.elapsed_ms,"distance_m":solution.total_distance_m,
                    "objective_cost":solution.objective_cost,
                    "duration_s":solution.total_duration_s})
                );
            } else {
                println!("{{\"valid\":true}}");
            }
            Ok(())
        }
        "replan" => emit(
            &replan(&read::<ReplanRequest>(arg(2)?)?).map_err(|e| failure("replan_failed", e))?,
            args.get(3),
        ),
        "validate-replan" => {
            verify_replan(
                &read::<ReplanRequest>(arg(2)?)?,
                &read::<ReplanResult>(arg(3)?)?,
            )
            .map_err(|e| (1, serde_json::json!({"valid":false,"errors":e})))?;
            println!("{{\"valid\":true}}");
            Ok(())
        }
        _ => Err(failure("unknown_command", vec![arg(1)?.clone()])),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, error)) => {
            eprintln!("{error}");
            ExitCode::from(code)
        }
    }
}
