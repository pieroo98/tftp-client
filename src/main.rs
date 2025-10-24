use std::fs::File;
use std::io::Write;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;
use tftp_client::{upload, download};

/// Invia dati ASCII al TFTP server (STM32)
fn write_to_tftp(server: &str, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let server_addr: SocketAddr = server.parse()?;

    // Crea un socket UDP locale
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(2)))?;

    // Parametri TFTP
    let timeout = Duration::from_secs(2);
    let max_timeout = Duration::from_secs(5);
    let retries = 3;

    upload("buffer", data, &socket, server_addr, timeout, max_timeout, retries)?;

    println!("✅ Dati inviati con successo al server {}", server);
    Ok(())
}

/// Legge i dati dal TFTP server e li salva in un file locale
fn read_from_tftp(server: &str, out_filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let server_addr: SocketAddr = server.parse()?;

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(2)))?;

    let timeout = Duration::from_secs(2);
    let max_timeout = Duration::from_secs(5);
    let retries = 3;

    let data = download("buffer", &socket, server_addr, timeout, max_timeout, retries)?;

    let mut file = File::create(out_filename)?;
    file.write_all(&data)?;
    println!("✅ Dati letti dal server e salvati in {}", out_filename);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_ip = "192.168.2.3:69"; // IP del tuo TFTP server attivo
    let testo = b"Prova TFTP!";

    // Invia i dati
    write_to_tftp(server_ip, testo)?;

    // Attendi un attimo prima di leggere
    std::thread::sleep(std::time::Duration::from_secs(2));

    // Scarica i dati ricevuti (per verifica)
    read_from_tftp(server_ip, "verifica_output.txt")?;

    println!("Operazione TFTP completata con successo!");
    Ok(())
}
