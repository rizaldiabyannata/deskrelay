mod display;
mod media;
mod recover;
use std::process::ExitCode;
fn read(path: &str) -> Result<serde_json::Value, String> {
    let bytes = std::fs::read(path).map_err(|_| "Inventaris tidak terbaca")?;
    serde_json::from_slice(&bytes).map_err(|_| "JSON tidak valid".into())
}
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "recover" => recover::run(false)?,
        [cmd, flag] if cmd == "recover" && flag == "--button" => recover::run(true)?,
        [cmd] if cmd == "probe" => println!("{}", display::probe()?),
        [cmd, port] if cmd == "media" => println!(
            "{}",
            media::check(
                media::inspect,
                port.parse().map_err(|_| "Port tidak valid")?
            )?
        ),
        [cmd, first, live, tail @ ..] if cmd == "audit" && tail.len() <= 1 => {
            let last = tail.first().map(|p| read(p)).transpose()?;
            let name = display::audit::audit(&read(first)?, &read(live)?, last.as_ref())?;
            println!(
                "Layout sesuai untuk {name}. Periksa kepemilikan dan lokasi editor secara manual."
            );
        }
        _ => return Err(
            "Gunakan deskrelay recover [--button] | probe | media PORT | audit AWAL AKTIF [AKHIR]"
                .into(),
        ),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
