use routeforge::{
    Problem, ReplanRequest, ReplanResult, Solution, replan, solve, solve_seeded, verify,
    verify_replan,
};
use std::{
    env, fs,
    io::{self, BufRead, Write},
    process::ExitCode,
};
type Error = (u8, serde_json::Value);
fn failure(kind: &str, errors: Vec<String>) -> Error {
    (2, serde_json::json!({"error":kind,"details":errors}))
}
fn read<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, Error> {
    let bytes = fs::read(path).map_err(|e| failure("read_failed", vec![e.to_string()]))?;
    serde_json::from_slice(&bytes).map_err(|e| failure("invalid_input", vec![e.to_string()]))
}
fn emit<T: serde::Serialize>(value: &T, path: Option<&String>) -> Result<(), Error> {
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|e| failure("encode_failed", vec![e.to_string()]))?;
    if let Some(path) = path {
        let temp = format!("{path}.tmp-{}", std::process::id());
        fs::write(&temp, bytes).map_err(|e| failure("write_failed", vec![e.to_string()]))?;
        fs::rename(&temp, path).map_err(|e| failure("publish_failed", vec![e.to_string()]))?;
    } else {
        io::stdout()
            .write_all(&bytes)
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
        "routeforge solve problem.json [solution.json] | improve problem.json previous.json [solution.json] | validate problem.json solution.json | replan request.json [result.json] | validate-replan request.json result.json | stream".into()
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
        "validate" => {
            verify(&read::<Problem>(arg(2)?)?, &read::<Solution>(arg(3)?)?)
                .map_err(|e| (1, serde_json::json!({"valid":false,"errors":e})))?;
            println!("{{\"valid\":true}}");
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
