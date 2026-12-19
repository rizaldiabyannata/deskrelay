use std::{
    fs::File,
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    process::Command,
    time::Duration,
};

const GUIDE: &str = "Pemulihan belum terverifikasi. Periksa swaymsg -t get_outputs dan swaymsg -t get_tree. Pindahkan jendela dengan swaymsg '[con_id=ID] move container to output TUJUAN', lalu swaymsg '[con_id=ID] focus'. Periksa jurnal sebelum mencoba kembali.";

pub fn run(button: bool) -> Result<(), String> {
    if button
        && !Command::new("zenity")
            .args([
                "--question",
                "--text=Hentikan siaran dan kembalikan jendela?",
                "--ok-label=Pulihkan jendela",
                "--cancel-label=Batal",
            ])
            .status()
            .map_err(|_| "Dialog tidak tersedia, gunakan deskrelay recover")?
            .success()
    {
        return Err("Pemulihan dibatalkan".into());
    }
    recover().map_err(|_| GUIDE)?;
    println!("Pemulihan terverifikasi");
    Ok(())
}

fn recover() -> std::io::Result<()> {
    let runtime = PathBuf::from(
        std::env::var_os("XDG_RUNTIME_DIR").ok_or_else(|| std::io::Error::other("Runtime"))?,
    );
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(runtime.join("deskrelay.lock"))?;
    if let Err(err) = lock.try_lock() {
        if !matches!(err, std::fs::TryLockError::WouldBlock) {
            return Err(err.into());
        }
        let mut stream = UnixStream::connect(runtime.join("deskrelay-control.sock"))?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.write_all(b"recover\n")?;
        let mut reply = [0; 2];
        stream.read_exact(&mut reply)?;
        if &reply != b"ok" {
            return Err(std::io::Error::other("Host sibuk"));
        }
        for _ in 0..100 {
            if lock.try_lock().is_ok() {
                return restore(runtime);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        return Err(std::io::Error::other("Host belum berhenti"));
    }
    restore(runtime)
}

fn restore(runtime: PathBuf) -> std::io::Result<()> {
    let status = Command::new("python3")
        .arg(deskrelay::scripts().join("h3/output.py"))
        .arg("recover")
        .arg(runtime.join("deskrelay-output.json"))
        .status()?;
    if !status.success() {
        return Err(std::io::Error::other("Periksa output"));
    }
    Ok(())
}
