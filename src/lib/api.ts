import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  AudioPayload,
  CurriculumTopic,
  DailyTask,
  DashboardSummary,
  DiagnosticQuestion,
  DiagnosticResult,
  LocalValidationResult,
  NewWordInput,
  SentenceEntry,
  SentenceSubmitResponse,
  StudyCard,
  Word,
  WordProgress,
  WordWithProgress,
} from "../types";

export const api = {
  getDashboardSummary: () => invoke<DashboardSummary>("get_dashboard_summary"),
  getStudyQueue: (limit = 20) => invoke<StudyCard[]>("get_study_queue", { limit }),
  submitWordReview: (wordId: number, rating: number) =>
    invoke<WordProgress>("submit_word_review", { wordId, rating }),
  validateSentencePreview: (wordId: number, sentence: string) =>
    invoke<LocalValidationResult>("validate_sentence_preview", { wordId, sentence }),
  submitUserSentence: (wordId: number, sentence: string, requestAiFeedback: boolean) =>
    invoke<SentenceSubmitResponse>("submit_user_sentence", {
      wordId,
      sentence,
      requestAiFeedback,
    }),
  getSentenceHistory: (limit = 100) =>
    invoke<SentenceEntry[]>("get_sentence_history", { limit }),
  markAllAiFeedbackRead: () => invoke<void>("mark_all_ai_feedback_read"),
  getWordPronunciation: (word: string) =>
    invoke<AudioPayload>("get_word_pronunciation", { word }),
  getCurriculum: () => invoke<CurriculumTopic[]>("get_curriculum"),
  toggleCurriculumSubtopic: (topicId: string, subtopicId: string) =>
    invoke<CurriculumTopic>("toggle_curriculum_subtopic", { topicId, subtopicId }),
  getDailyTasks: (date?: string) => invoke<DailyTask[]>("get_daily_tasks", { date }),
  saveDailyTask: (input: {
    id?: number;
    taskDate?: string;
    topicId?: string | null;
    title: string;
    description: string;
    taskType: string;
    estimatedMinutes: number;
    userNotes?: string;
  }) => invoke<DailyTask[]>("save_daily_task", { input }),
  toggleDailyTask: (taskId: number) =>
    invoke<DailyTask[]>("toggle_daily_task", { taskId }),
  deleteDailyTask: (taskId: number) =>
    invoke<DailyTask[]>("delete_daily_task", { taskId }),
  regenerateTodayTasks: () => invoke<DailyTask[]>("regenerate_today_tasks"),
  getDiagnosticQuestions: () =>
    invoke<DiagnosticQuestion[]>("get_diagnostic_questions"),
  submitDiagnosticTest: (answers: { questionId: string; selectedIndex: number | null }[]) =>
    invoke<DiagnosticResult>("submit_diagnostic_test", { submission: { answers } }),
  getLatestDiagnosticResult: () =>
    invoke<DiagnosticResult | null>("get_latest_diagnostic_result"),
  listAllWords: (search?: string, posFilter?: string) =>
    invoke<WordWithProgress[]>("list_all_words", { search, posFilter }),
  addCustomWord: (input: NewWordInput) => invoke<Word>("add_custom_word", { input }),
  exportWordsJson: () => invoke<string>("export_words_json"),
  importWordsPayload: (format: "json" | "csv", content: string) =>
    invoke<number>("import_words_payload", { format, content }),
  getAppSettings: () => invoke<AppSettings>("get_app_settings"),
  updateAppSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_app_settings", { settings }),
};
