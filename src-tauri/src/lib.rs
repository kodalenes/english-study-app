pub mod ai_queue;
pub mod audio;
pub mod commands;
pub mod db;
pub mod diagnostic;
pub mod fsrs;
pub mod models;
pub mod planner;
pub mod validator;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(err) = db::init_database() {
        eprintln!("Database initialization failed: {}", err);
    }

    tauri::Builder::default()
        .setup(|app| {
            ai_queue::spawn_ai_worker(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard_summary,
            commands::get_study_queue,
            commands::submit_word_review,
            commands::validate_sentence_preview,
            commands::submit_user_sentence,
            commands::get_sentence_history,
            commands::mark_all_ai_feedback_read,
            commands::get_word_pronunciation,
            commands::get_curriculum,
            commands::toggle_curriculum_subtopic,
            commands::get_daily_tasks,
            commands::save_daily_task,
            commands::toggle_daily_task,
            commands::delete_daily_task,
            commands::regenerate_today_tasks,
            commands::get_diagnostic_questions,
            commands::submit_diagnostic_test,
            commands::get_latest_diagnostic_result,
            commands::list_all_words,
            commands::add_custom_word,
            commands::export_words_json,
            commands::import_words_payload,
            commands::get_app_settings,
            commands::update_app_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running YÖKDİL Fen Studio");
}
