#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone)]
struct DnsServer {
    name: String,
    ip_v4: String,
    ip_v6: String,
    #[serde(rename = "type")]
    server_type: String,
}

#[tauri::command]
fn get_dns_list() -> Vec<DnsServer> {
    // JSON dosyasını derleme anında doğrudan exe'nin içine gömer
    let data = include_str!("dns_servers.json");
    serde_json::from_str(data).expect("JSON formatı hatalı!")
}

#[tauri::command]
fn test_dns_speed(ip: String) -> Result<u128, String> {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();

    let query: [u8; 29] = [
        0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 
        0x00, 0x00, 0x00, 0x00, 0x07, b'e', b'x', b'a', 
        b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 
        0x00, 0x00, 0x01, 0x00, 0x01,
    ];

    let target = format!("{}:53", ip);
    let start = Instant::now();

    socket.send_to(&query, &target).map_err(|e| e.to_string())?;

    let mut buf = [0u8; 512];
    match socket.recv_from(&mut buf) {
        Ok(_) => Ok(start.elapsed().as_millis() as u128),
        Err(_) => Err("Zaman Aşımı".to_string()),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_dns_list, test_dns_speed])
        .run(tauri::generate_context!())
        .expect("Tauri çalışırken hata oluştu");
}