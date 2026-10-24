use std::{
    io::{self, Read},
    process::ExitCode,
};
fn main() -> ExitCode {
    let result = (|| {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| vec![e.to_string()])?;
        let request: routeforge_business::Request =
            serde_json::from_str(&text).map_err(|e| vec![e.to_string()])?;
        routeforge_business::optimize(&request)
    })();
    match result {
        Ok(value) => {
            println!(
                "{}",
                serde_json::to_string(&value).expect("serializable result")
            );
            ExitCode::SUCCESS
        }
        Err(errors) => {
            eprintln!("{}", serde_json::json!({"errors":errors}));
            ExitCode::FAILURE
        }
    }
}
