#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{env, fs, path::PathBuf, process::Command};

const BOARD: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/target/release/mindnotes-rs.exe"
));
const PEN: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/target/release/mindnotes-pen.exe"
));

fn main() {
    if let Err(error) = install() {
        eprintln!("MindNotes Pro 安装失败: {error}");
        std::process::exit(1);
    }
}

fn install() -> Result<(), Box<dyn std::error::Error>> {
    let local_app_data = env::var_os("LOCALAPPDATA").ok_or("找不到 LOCALAPPDATA")?;
    let app_dir = PathBuf::from(local_app_data)
        .join("Programs")
        .join("MindNotes Pro");
    fs::create_dir_all(&app_dir)?;
    fs::write(app_dir.join("mindnotes-rs.exe"), BOARD)?;
    fs::write(app_dir.join("mindnotes-pen.exe"), PEN)?;

    let start_menu = PathBuf::from(env::var_os("APPDATA").ok_or("找不到 APPDATA")?)
        .join("Microsoft/Windows/Start Menu/Programs/MindNotes Pro");
    fs::create_dir_all(&start_menu)?;
    let app = app_dir.to_string_lossy().replace('\\', "\\\\");
    let menu = start_menu.to_string_lossy().replace('\\', "\\\\");
    let script = format!(
        "$w=New-Object -ComObject WScript.Shell; $a=$w.CreateShortcut('{menu}\\\\MindNotes Pro.lnk'); $a.TargetPath='{app}\\\\mindnotes-rs.exe'; $a.Save(); $b=$w.CreateShortcut('{menu}\\\\MindNotes Floating Pen.lnk'); $b.TargetPath='{app}\\\\mindnotes-pen.exe'; $b.Save()",
        app = app,
        menu = menu
    );
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()?;
    if !status.success() {
        return Err("无法创建开始菜单快捷方式".into());
    }

    let uninstall_script = app_dir.join("uninstall.ps1");
    let uninstall_script_text = format!(
        "$ErrorActionPreference = 'SilentlyContinue'\n$start = '{}'\nRemove-Item -LiteralPath $start -Recurse -Force\nRemove-Item -LiteralPath 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MindNotes Pro' -Force\nRemove-Item -LiteralPath $PSScriptRoot -Recurse -Force",
        start_menu.display().to_string().replace('\'', "''")
    );
    fs::write(&uninstall_script, uninstall_script_text.as_bytes())?;
    let uninstall = format!(
        "powershell.exe -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        uninstall_script.display()
    );
    let registry = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\MindNotes Pro";
    for (name, value) in [
        (
            "DisplayName",
            concat!("MindNotes Pro ", env!("CARGO_PKG_VERSION")),
        ),
        ("UninstallString", uninstall.as_str()),
    ] {
        let status = Command::new("reg.exe")
            .args([
                "add", registry, "/v", name, "/t", "REG_SZ", "/d", value, "/f",
            ])
            .status()?;
        if !status.success() {
            return Err("无法写入卸载信息".into());
        }
    }

    Command::new(app_dir.join("mindnotes-rs.exe")).spawn()?;
    Ok(())
}
