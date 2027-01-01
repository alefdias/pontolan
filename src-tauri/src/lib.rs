//! PontoLAN core: ties together database, identity, network, and commands.

mod commands;
pub mod crypto;
mod discovery;
mod inatividade;
mod limite;
mod log;
mod net;
pub mod protocol;
mod seguranca;
mod store;
mod wol;
mod zipar;

use std::{path::PathBuf, sync::Arc};

use anyhow::{anyhow, Context, Result};
use tauri::Manager;

use crate::{
    crypto::Identidade,
    net::{AppState, PORTA_PADRAO},
    store::Store,
};

/// Folder where identity and database live: `~/.config/pontolan` (or
/// `%APPDATA%\pontolan` on Windows).
fn pasta_dados() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| anyhow!("não encontrei a pasta de configuração do sistema"))?
        .join("pontolan");

    std::fs::create_dir_all(&dir)
        .with_context(|| format!("criando {}", dir.display()))?;

    Ok(dir)
}

fn nome_padrao() -> String {
    hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .ok()
        .filter(|h| !h.trim().is_empty())
        .unwrap_or_else(|| "esta-maquina".to_string())
}

pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin: ensures a single PontoLAN instance.
        // If the app is already open (logon, shortcut, update), just brings the
        // existing window to the front instead of opening a second process.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(janela) = app.get_webview_window("main") {
                let _ = janela.show();
                let _ = janela.unminimize();
                let _ = janela.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let dados = pasta_dados()?;
            log::iniciar(&dados);
            let identidade = Identidade::carregar_ou_criar(&dados)?;
            let db = Store::abrir(&dados.join("pontolan.db"))?;

            let nome = db
                .obter_config("nome")?
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(nome_padrao);

            let (listener, porta) =
                tauri::async_runtime::block_on(net::abrir_listener(PORTA_PADRAO))
                    .context("abrindo a porta de escuta")?;

            let state = Arc::new(AppState::novo(
                app.handle().clone(),
                identidade,
                nome,
                porta,
                db,
                dados,
            ));

            // Migrates old audio files from Downloads/temp to the app's internal folder.
            net::migrar_audios_para_sistema(&state);

            app.manage(state.clone());

            let escuta = state.clone();
            tauri::async_runtime::spawn(async move {
                net::aceitar_conexoes(escuta, listener).await;
            });

            discovery::iniciar(state.clone());
            zipar::limpar_antigos();

            // Automatic presence: marks "ocupado" after the configured idle
            // threshold and restores "disponivel" when input resumes. Runs in
            // the backend so it keeps working while minimized or in the tray.
            let presenca_auto = state.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    presenca_auto.avaliar_inatividade();
                }
            });

            // Keeps connections active automatically in the background (even minimized/to tray)
            let reconectar = state.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                loop {
                    let lista = reconectar.db().contatos().ok();
                    if let Some(contatos) = lista {
                        for c in contatos {
                            if !reconectar.esta_online(&c.nome) {
                                let st = reconectar.clone();
                                let nome_c = c.nome.clone();
                                tauri::async_runtime::spawn(async move {
                                    let _ = net::discar(st, nome_c).await;
                                });
                            }
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                }
            });

            garantir_inicio_windows();
            configurar_janela(app)?;
            configurar_bandeja(app)?;
            if let Some(janela) = app.get_webview_window("main") {
                let _ = janela.unminimize();
                let _ = janela.show();
                let _ = janela.set_focus();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::list_contacts,
            commands::list_conversations,
            commands::list_messages,
            commands::add_contact,
            commands::update_contact,
            commands::remove_contact,
            commands::connect,
            commands::send_message,
            commands::typing,
            commands::call_signal,
            commands::remote_signal,
            commands::remote_input,
            commands::capture_primary_screen,
            commands::save_clipboard_image,
            commands::save_voice_note,
            commands::open_file,
            commands::open_folder,
            commands::clear_conversation,
            commands::mark_read,
            commands::diagnose,
            commands::discovered,
            commands::export_conversation,
            commands::export_contacts,
            commands::import_contacts,
            commands::update_settings,
            commands::set_privacy,
            commands::discover_now,
            commands::request_peer_by_ip,
            commands::respond_pair_request,
            commands::send_file,
            commands::accept_file,
            commands::reject_file,
            commands::cancel_file,
            commands::search_messages,
            commands::log_call,
            commands::list_calls,
            commands::missed_calls,
            commands::mark_calls_seen,
            commands::set_presence,
            commands::set_auto_away,
            commands::registrar_atividade,
            commands::diagnostico_sistema,
            commands::ler_logs,
            commands::exportar_diagnostico,
            commands::set_contact_mac,
            commands::wake_on_lan,
            commands::send_path,
            commands::show_toast_popup,
            commands::hide_toast_popup,
            commands::open_from_popup,
        ])
        .run(tauri::generate_context!())
        .expect("erro fatal ao iniciar o PontoLAN");
}

/// On Windows, closing the window hides it to the tray instead of exiting.
#[cfg(windows)]
fn configurar_janela(app: &tauri::App) -> Result<()> {
    let janela = app
        .get_webview_window("main")
        .ok_or_else(|| anyhow!("janela principal não encontrada"))?;

    let handle = janela.clone();
    janela.on_window_event(move |evento| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
            api.prevent_close();
            let _ = handle.hide();
        }
    });

    Ok(())
}

#[cfg(not(windows))]
fn configurar_janela(_app: &tauri::App) -> Result<()> {
    Ok(())
}

#[cfg(windows)]
fn configurar_bandeja(app: &tauri::App) -> Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let abrir = MenuItem::with_id(app, "abrir", "Abrir PontoLAN", true, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&abrir, &sair])?;

    let icone = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| anyhow!("ícone da janela não carregado"))?;

    TrayIconBuilder::with_id("pontolan")
        .icon(icone)
        .tooltip("PontoLAN")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evento| match evento.id.as_ref() {
            "abrir" => mostrar_janela(app),
            "sair" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|bandeja, evento| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = evento
            {
                mostrar_janela(bandeja.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg(windows)]
fn mostrar_janela(app: &tauri::AppHandle) {
    if let Some(janela) = app.get_webview_window("main") {
        let _ = janela.show();
        let _ = janela.unminimize();
        let _ = janela.set_focus();
    }
}

#[cfg(not(windows))]
fn configurar_bandeja(_app: &tauri::App) -> Result<()> {
    Ok(())
}

#[cfg(windows)]
fn garantir_inicio_windows() {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    if let Ok(exe) = std::env::current_exe() {
        let valor = format!("\"{}\"", exe.to_string_lossy());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((chave, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        {
            let _ = chave.set_value("PontoLAN", &valor);
        }
    }
}

#[cfg(not(windows))]
fn garantir_inicio_windows() {}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn asset_protocol_libera_sistema_e_downloads() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let security = &conf["app"]["security"];
        assert_eq!(
            security["assetProtocol"]["enable"].as_bool(),
            Some(true),
            "assetProtocol.enable precisa estar ligado para tocar áudio/imagem no app"
        );
        let escopo = security["assetProtocol"]["scope"]
            .as_array()
            .expect("assetProtocol.scope precisa ser uma lista");
        let escopo: Vec<&str> = escopo.iter().filter_map(|v| v.as_str()).collect();
        assert!(
            escopo.iter().any(|p| p.contains("$CONFIG/pontolan")),
            "faltou liberar $CONFIG/pontolan/**: {escopo:?}"
        );
        assert!(
            escopo.iter().any(|p| p.starts_with("$DOWNLOAD")),
            "faltou liberar $DOWNLOAD/**: {escopo:?}"
        );
    }

    #[test]
    fn tauri_compila_com_protocol_asset() {
        let manifest = include_str!("../Cargo.toml");
        assert!(
            manifest.matches("protocol-asset").count() >= 2,
            "o feature protocol-asset do tauri precisa estar ativo no Windows e no Linux"
        );
    }
}
