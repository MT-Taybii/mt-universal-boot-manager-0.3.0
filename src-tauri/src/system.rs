use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
pub struct HostInfo { pub os: String, pub arch: String, pub firmware: String, pub app_version: String }
#[derive(Serialize)]
pub struct DiskInfo { pub name: String, pub model: String, pub size: String, pub partition_table: String, pub removable: bool }

pub fn host_info() -> HostInfo {
    let os = std::env::consts::OS.to_string();
    let firmware = detect_firmware(&os);
    HostInfo { os, arch: std::env::consts::ARCH.to_string(), firmware, app_version: env!("CARGO_PKG_VERSION").to_string() }
}
fn detect_firmware(os: &str) -> String {
    if os == "linux" {
        if std::path::Path::new("/sys/firmware/efi").exists() { "UEFI".into() } else { "Legacy BIOS / Unknown".into() }
    } else if os == "windows" {
        let out = Command::new("powershell").args(["-NoProfile", "-Command", "(Get-ItemProperty -Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control').PEFirmwareType"]).output();
        match out {
            Ok(o) => { let s = String::from_utf8_lossy(&o.stdout); if s.trim()=="2" {"UEFI".into()} else if s.trim()=="1" {"Legacy BIOS".into()} else {"Unknown".into()} },
            Err(_) => "Unknown".into()
        }
    } else if os == "macos" { "Apple EFI".into() } else { "Unknown".into() }
}

pub fn list_disks() -> Result<Vec<DiskInfo>, String> {
    let os = std::env::consts::OS;
    if os == "linux" {
        let out = Command::new("lsblk").args(["-J", "-b", "-d", "-o", "NAME,MODEL,SIZE,PTTYPE,RM,TYPE"]).output().map_err(|e| format!("Could not run lsblk: {e}"))?;
        if !out.status.success() { return Err("lsblk returned an error".into()); }
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        if let Some(items) = v["blockdevices"].as_array() {
            for d in items {
                if d["type"].as_str() != Some("disk") { continue; }
                let bytes = d["size"].as_u64().unwrap_or(0);
                result.push(DiskInfo {
                    name: d["name"].as_str().unwrap_or("unknown").to_string(),
                    model: d["model"].as_str().unwrap_or("").trim().to_string(),
                    size: human_size(bytes),
                    partition_table: d["pttype"].as_str().unwrap_or("Unknown").to_uppercase(),
                    removable: d["rm"].as_bool().unwrap_or(false),
                });
            }
        }
        Ok(result)
    } else if os == "windows" {
        let script = "Get-Disk | Select-Object Number,FriendlyName,Size,PartitionStyle,IsBoot,IsSystem | ConvertTo-Json -Compress";
        let out = Command::new("powershell").args(["-NoProfile", "-Command", script]).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err("PowerShell Get-Disk failed. Try running normally under your user account.".into()); }
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("Disk JSON parse failed: {e}"))?;
        let rows = if let Some(a)=v.as_array(){a.clone()} else {vec![v]};
        Ok(rows.iter().map(|d| DiskInfo {
            name: format!("Disk {}", d["Number"].as_u64().unwrap_or(0)),
            model: d["FriendlyName"].as_str().unwrap_or("").to_string(),
            size: human_size(d["Size"].as_u64().unwrap_or(0)),
            partition_table: d["PartitionStyle"].as_str().unwrap_or("Unknown").to_string(),
            removable: false
        }).collect())
    } else if os == "macos" {
        let out = Command::new("diskutil").args(["list", "-plist"]).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err("diskutil could not list disks".into()); }
        Ok(vec![DiskInfo { name: "Disk list available".into(), model: "Detailed macOS disk parsing planned".into(), size: "—".into(), partition_table: "Use Disk Utility for details".into(), removable: false }])
    } else { Ok(Vec::new()) }
}
fn human_size(bytes: u64) -> String {
    const G: f64 = 1_073_741_824.0;
    if bytes == 0 { "Unknown".into() } else if bytes as f64 >= G { format!("{:.1} GB", bytes as f64/G) } else { format!("{:.0} MB", bytes as f64/1_048_576.0) }
}