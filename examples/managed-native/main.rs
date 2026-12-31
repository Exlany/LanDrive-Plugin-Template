// Local handler harness only. The host transport is deliberately out of scope.
fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(text) = args.next() else {
        return std::process::ExitCode::FAILURE;
    };
    if args.next().is_some() || text.chars().count() > 1024 {
        return std::process::ExitCode::FAILURE;
    }
    println!("{{\"bytes\":{}}}", text.len());
    std::process::ExitCode::SUCCESS
}
