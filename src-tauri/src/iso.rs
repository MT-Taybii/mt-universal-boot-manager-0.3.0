use serde::Serialize;
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::Path};

#[derive(Serialize)]
pub struct IsoReport {
    pub file_name: String, pub size: String, pub iso9660: bool, pub volume_label: String,
    pub el_torito: bool, pub boot_platforms: Vec<String>, pub notes: Vec<String>
}
pub fn inspect(path: &str) -> Result<IsoReport, String> {
    let p = Path::new(path);
    let mut f = File::open(p).map_err(|e| format!("Cannot open ISO: {e}"))?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    if len < 17 * 2048 { return Err("File is too small to be a standard ISO image.".into()); }
    let mut iso9660 = false; let mut label = String::new(); let mut boot_sector = None;
    for i in 16u64..=63 {
        f.seek(SeekFrom::Start(i * 2048)).map_err(|e| e.to_string())?;
        let mut b = [0u8; 2048]; f.read_exact(&mut b).map_err(|e| e.to_string())?;
        if &b[1..6] == b"CD001" && b[6] == 1 {
            if b[0] == 1 { iso9660 = true; label = String::from_utf8_lossy(&b[40..72]).trim().to_string(); }
            if b[0] == 0 && &b[7..23] == b"EL TORITO SPECIFICATION" {
                boot_sector = Some(u32::from_le_bytes([b[71],b[72],b[73],b[74]]) as u64);
            }
            if b[0] == 255 { break; }
        }
    }
    let mut platforms = Vec::new();
    if let Some(lba) = boot_sector {
        f.seek(SeekFrom::Start(lba * 2048)).map_err(|e| e.to_string())?;
        let mut cat = [0u8; 2048]; f.read_exact(&mut cat).map_err(|e| e.to_string())?;
        if cat[0] == 1 && cat[30] == 0x55 && cat[31] == 0xAA {
            let id = cat[1];
            platforms.push(match id { 0 => "BIOS x86".to_string(), 1 => "PowerPC".to_string(), 2 => "Mac".to_string(), 0xef => "EFI".to_string(), n => format!("Unknown platform 0x{n:02x}") });
            for entry in cat[32..].chunks(32) {
                if entry.len() < 32 || entry[0] == 0x91 || entry[0] == 0x90 { continue; }
                if entry[0] == 0x88 && !platforms.contains(&"BIOS x86".to_string()) { platforms.push("Bootable catalog entry".into()); }
            }
        }
    }
    let mut notes = Vec::new();
    notes.push(if iso9660 {"ISO9660 volume descriptor found.".into()} else {"ISO9660 descriptor not found; image may use another layout.".into()});
    notes.push(if boot_sector.is_some() {"El Torito boot record found.".into()} else {"No El Torito boot record found in scanned descriptor range.".into()});
    notes.push("This is static inspection only; hybrid, UEFI, GRUB, Windows Setup and vendor-specific boot rules need further validation.".into());
    notes.push("A detected platform does not guarantee compatibility with this computer's firmware or partition layout.".into());
    Ok(IsoReport {
        file_name: p.file_name().and_then(|x| x.to_str()).unwrap_or("ISO image").to_string(),
        size: format!("{:.2} GB", len as f64 / 1_073_741_824.0),
        iso9660, volume_label: label, el_torito: boot_sector.is_some(), boot_platforms: platforms, notes
    })
}