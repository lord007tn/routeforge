# Run your first route

RouteForge reads a JSON request and returns a plan. The example uses a fictional
bus and a directed travel matrix. It runs locally without API keys, a map service
or a database.

## Check a download

Get the archive for your machine and `SHA256SUMS` from the
[v0.8.1 release](https://github.com/lord007tn/routeforge/releases/tag/v0.8.1).
The checksum checks the archive against the published file. The binaries are
unsigned. On Linux x86-64, including WSL, run these commands in a fresh directory.

```sh
base=https://github.com/lord007tn/routeforge/releases/download/v0.8.1
file=routeforge-0.8.1-linux-x86_64.tar.gz
curl -fLO "$base/$file"
curl -fLO "$base/SHA256SUMS"
grep -F "  $file" SHA256SUMS | sha256sum -c - &&
  tar -xzf "$file" && cd routeforge-0.8.1-linux-x86_64
```

On Windows x64, open PowerShell in an empty directory.

```powershell
$base = "https://github.com/lord007tn/routeforge/releases/download/v0.8.1"
$file = "routeforge-0.8.1-windows-x86_64.zip"
Invoke-WebRequest "$base/$file" -OutFile $file
Invoke-WebRequest "$base/SHA256SUMS" -OutFile SHA256SUMS
$hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLowerInvariant()
if ((Get-Content SHA256SUMS) -cnotcontains "$hash  $file") { throw "Checksum mismatch" }
Expand-Archive -LiteralPath $file -DestinationPath .
Set-Location routeforge-0.8.1-windows-x86_64
```

## Solve and replay

From the extracted folder, run these commands. In PowerShell replace
`./routeforge` with `./routeforge.exe`.

```sh
./routeforge --version
./routeforge solve quickstart.json plan.json
./routeforge validate-summary quickstart.json plan.json
```

Look for `valid: true`, `dispatchable: true`, one served job, two served
activities and zero unassigned jobs. The bus travels 1,000 m to board the
group, 1,500 m to drop it off and 2,400 m back to the depot. The route takes
870 seconds including traffic, waiting and service. Open `plan.json` and
inspect `routes[0].visits` to see the clock and load after each visit.

**Try a capacity failure.** In a copy of the request, change the vehicle's
`capacity` to `[2, 1000]` and `config.allow_partial` to `true`. Solve to a
new output file and validate against the changed input. The three passengers
cannot fit. The summary should show zero jobs served and one unassigned.
With partial work allowed here, both `valid` and `dispatchable` remain true.
Require an empty `unassigned` list when every job must be served.

## Build from source

Use rustup with Rust 1.99.0, a system linker and Git. The commands below are
tested on Linux. For other platforms, build from source if a binary is unavailable.

```sh
git clone --branch v0.8.1 --depth 1 https://github.com/lord007tn/routeforge.git
cd routeforge/engines/routeforge-v3
cargo build --release --locked
./target/release/routeforge solve examples/quickstart.json plan.json
./target/release/routeforge validate-summary examples/quickstart.json plan.json
cargo doc --locked --no-deps
```

Open `target/doc/routeforge/index.html` for the local API reference.
For a CLI on your PATH, run `cargo install --locked --path .` from the engine
directory. To run the [Python replanning and session demos](../examples/live/README.md),
return to the repository root. They require only Python's standard library and
the built CLI. [Node integration](../engines/routeforge-v3/INTEGRATION.md)
uses the same JSON interface.

## Embed in Rust

Add the following entries under `[dependencies]` in a Rust application.
Pin the tag to keep solver changes explicit.

```toml
routeforge = { git = "https://github.com/lord007tn/routeforge", tag = "v0.8.1" }
serde_json = "1"
```

Save the [example input](../engines/routeforge-v3/examples/quickstart.json)
as `quickstart.json` in the application root. Put this in `src/main.rs` and
run `cargo +1.99.0 run --release`.

```rust
use routeforge::{Problem, solve, verify};

fn main() -> Result<(), String> {
    let input = std::fs::read("quickstart.json").map_err(|e| e.to_string())?;
    let problem: Problem = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
    let plan = solve(&problem).map_err(|errors| errors.join(", "))?;
    verify(&problem, &plan).map_err(|errors| errors.join(", "))?;
    if !plan.dispatchable || !plan.unassigned.is_empty() {
        return Err(format!("Review required for {} unassigned jobs", plan.unassigned.len()));
    }
    println!("{} m", plan.total_distance_m);
    Ok(())
}
```

## Adapt the example

- Give each location a stable ID. A place references its zero-based index.
  Matrix rows are origins, columns are destinations. Use metres and seconds.
- Keep capacities and load changes in the order of `resources`. A positive
  pickup and matching negative delivery belong to the same job.
- Set time windows, shifts and conditions relative to one clock. Supply your
  own travel times. The engine cannot infer a road network from street names.
- Replay saved output against the exact original request. For live changes,
  keep the previous solution, observations and accepted commitments together.
  Use `validate-replan` on the resulting request and result.
- A search budget can be exceeded by parsing, construction and validation.
  A service should also enforce an external timeout and limit concurrency.
  Keep real passenger locations, credentials and provider snapshots private.

See the [input contract](../engines/routeforge-v3/INPUT.md),
[replanning contract](../engines/routeforge-v3/LIVE.md) and
[constraint limits](OPERATIONAL-CONSTRAINTS.md). For help, post a minimal
fictional example in [Discussions](https://github.com/lord007tn/routeforge/discussions).
