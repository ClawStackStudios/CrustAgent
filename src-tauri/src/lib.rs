pub mod ipc;

use tauri::{Manager, RunEvent};

use crustagent_core::security::redactor::Redactor;

use crate::ipc::{automation_cmds, brain_cmds, chat_cmds, dream_cmds, fs_cmds, pty_cmds, settings_cmds, workspace_cmds, AppState};

pub fn run() {
    // Install global secret redactor, redacted tracing subscriber, and redacted panic hook FIRST
    let redactor = Redactor::global();
    Redactor::install_boot_hooks(redactor.clone());

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let state = AppState::bootstrap(redactor.clone())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::ping,
            ipc::subscribe_events,
            settings_cmds::get_api_key_status,
            settings_cmds::set_api_key,
            settings_cmds::set_api_key_vault,
            settings_cmds::unlock_vault,
            settings_cmds::lock_vault,
            settings_cmds::delete_api_key,
            settings_cmds::list_models,
            settings_cmds::list_decision_models,
            settings_cmds::test_chat_model,
            settings_cmds::test_decision_model,
            settings_cmds::get_settings,
            settings_cmds::update_settings,
            settings_cmds::list_nudges,
            settings_cmds::upsert_custom_nudge,
            settings_cmds::delete_custom_nudge,
            settings_cmds::list_web_rules,
            settings_cmds::add_web_rule,
            settings_cmds::delete_web_rule,
            settings_cmds::list_classifier_conditions,
            settings_cmds::add_classifier_condition,
            settings_cmds::delete_classifier_condition,
            settings_cmds::clear_session_whitelist,
            workspace_cmds::list_workspaces,
            workspace_cmds::open_global_session,
            workspace_cmds::add_workspace,
            workspace_cmds::remove_workspace,
            workspace_cmds::get_workspace_settings,
            workspace_cmds::set_workspace_hooks_trusted,
            workspace_cmds::update_workspace_permission_mode,
            workspace_cmds::add_allowed_external_dir,
            workspace_cmds::remove_allowed_external_dir,
            workspace_cmds::delete_permission_rule,
            workspace_cmds::list_all_workspace_conversations,
            workspace_cmds::list_archived_workspace_conversations,
            workspace_cmds::list_conversations,
            workspace_cmds::create_conversation,
            workspace_cmds::rename_conversation,
            workspace_cmds::fork_conversation,
            workspace_cmds::archive_conversation,
            workspace_cmds::recall_archived_conversation,
            workspace_cmds::delete_conversation,
            workspace_cmds::get_conversation_detail,
            workspace_cmds::get_workspace_git_diff,
            fs_cmds::list_workspace_dir,
            fs_cmds::read_workspace_file,
            chat_cmds::send_message,
            chat_cmds::cancel_turn,
            chat_cmds::resolve_gate,
            chat_cmds::compact_conversation,
            chat_cmds::update_conversation_model,
            chat_cmds::set_conversation_reasoning_effort,
            chat_cmds::release_reconstruction_mode,
            chat_cmds::cancel_goal,
            chat_cmds::resume_goal,
            chat_cmds::exit_plan_mode,
            chat_cmds::kill_terminal_command,
            chat_cmds::run_user_terminal_command,
            chat_cmds::list_terminal_tasks,
            chat_cmds::dismiss_terminal_task,
            chat_cmds::list_workspace_terminal_history,
            pty_cmds::pty_spawn,
            pty_cmds::pty_write,
            pty_cmds::pty_resize,
            pty_cmds::pty_close,
            pty_cmds::pty_list,
            chat_cmds::resolve_question,
            brain_cmds::list_artifacts,
            brain_cmds::list_workspace_artifacts,
            brain_cmds::list_workspace_skills,
            brain_cmds::list_customizations_overview,
            brain_cmds::toggle_plugin,
            brain_cmds::toggle_plugin_hooks,
            brain_cmds::toggle_user_hook,
            brain_cmds::list_slash_commands,
            brain_cmds::get_session_story,
            brain_cmds::read_artifact,
            brain_cmds::get_brain_state,
            brain_cmds::promote_brain_entry,
            brain_cmds::forget_brain_entry,
            brain_cmds::list_agent_edits,
            brain_cmds::read_global_core_files,
            brain_cmds::save_global_core_file,
            brain_cmds::delete_global_core_file,
            dream_cmds::run_corpus_dream,
            dream_cmds::get_latest_dream_report,
            dream_cmds::apply_dream_proposal,
            dream_cmds::dismiss_dream_proposal,
            automation_cmds::list_automations,
            automation_cmds::create_automation,
            automation_cmds::toggle_automation,
            automation_cmds::delete_automation,
            automation_cmds::list_automation_runs,
            automation_cmds::run_automation_now,
            settings_cmds::resolve_option4,
        ])
        .build(tauri::generate_context!())
        .expect("error building CrustAgent Tauri desktop shell");

    app.run(|app_handle, event| {
        if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
            if let Some(state) = app_handle.try_state::<AppState>() {
                state.graceful_shutdown();
            }
        }
    });
}
