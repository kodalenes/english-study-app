export interface Word {
  id: number;
  lemma: string;
  pos: string;
  ipa: string;
  enDefinition: string;
  enSynonyms: string[];
  trMeaning: string;
  exampleEn: string;
  exampleTr: string;
  collocations: string[];
  inflections: string[];
  frequencyTier: number;
  audioUrl?: string | null;
  isCustom: boolean;
}

export interface WordProgress {
  wordId: number;
  state: "new" | "learning" | "review" | "relearning" | "known" | string;
  stability: number;
  difficulty: number;
  elapsedDays: number;
  scheduledDays: number;
  reps: number;
  lapses: number;
  dueAt: string;
  lastReviewAt?: string | null;
}

export interface LocalCheckItem {
  id: string;
  label: string;
  passed: boolean;
  severity: "pass" | "warn" | "fail" | string;
  detail: string;
}

export interface LocalValidationResult {
  score: number;
  passed: boolean;
  matchedForm?: string | null;
  checks: LocalCheckItem[];
}

export interface AiFeedback {
  grammarScore: number;
  naturalnessScore: number;
  isUsageCorrect: boolean;
  correctedSentence: string;
  explanationTr: string;
  academicTip: string;
}

export interface SentenceEntry {
  id: number;
  wordId: number;
  wordLemma: string;
  userSentence: string;
  localScore: number;
  localChecks: LocalCheckItem[];
  aiStatus: "none" | "queued" | "processing" | "done" | "failed" | string;
  aiFeedback?: AiFeedback | null;
  aiError?: string | null;
  isRead: boolean;
  createdAt: string;
  reviewedAt?: string | null;
}

export interface StudyCard {
  word: Word;
  progress: WordProgress;
  recentSentences: SentenceEntry[];
}

export interface Subtopic {
  id: string;
  title: string;
  done: boolean;
}

export interface CurriculumTopic {
  id: string;
  category: string;
  title: string;
  description: string;
  examQuestionNote: string;
  examWeight: number;
  masteryScore: number;
  completedUnits: number;
  totalUnits: number;
  subtopics: Subtopic[];
  lastStudiedAt?: string | null;
}

export interface DailyTask {
  id: number;
  taskDate: string;
  topicId?: string | null;
  title: string;
  description: string;
  taskType: string;
  estimatedMinutes: number;
  isDefaultGenerated: boolean;
  isCompleted: boolean;
  sortOrder: number;
  userNotes: string;
}

export interface AppSettings {
  examDate?: string | null;
  dailyStudyMinutes: number;
  dailyNewWords: number;
  theme: "light" | "dark" | string;
  audioAccent: "us" | "uk" | string;
  geminiApiKey: string;
  aiFeedbackEnabled: boolean;
}

export interface DiagnosticQuestion {
  id: string;
  section: string;
  topicId: string;
  tier: number;
  prompt: string;
  options: string[];
  correctIndex: number;
  explanationTr: string;
}

export interface TopicDiagnosticScore {
  topicId: string;
  title: string;
  score: number;
  correct: number;
  total: number;
}

export interface DiagnosticResult {
  id: number;
  takenAt: string;
  overallScore: number;
  estimatedBand: string;
  recommendedDailyWords: number;
  vocabTierScores: number[];
  topicScores: TopicDiagnosticScore[];
  priorityTopics: string[];
  wordsMarkedKnown: number;
}

export interface DashboardSummary {
  dueWordsCount: number;
  newWordsAvailable: number;
  reviewedToday: number;
  totalWords: number;
  masteredWords: number;
  streakDays: number;
  unreadAiFeedback: number;
  pendingAiQueue: number;
  daysUntilExam?: number | null;
  tasksToday: DailyTask[];
  topPriorityTopics: CurriculumTopic[];
  hasTakenDiagnostic: boolean;
}

export interface SentenceSubmitResponse {
  entry: SentenceEntry;
  validation: LocalValidationResult;
  queuedForAi: boolean;
}

export interface WordWithProgress {
  word: Word;
  progress: WordProgress;
}

export interface NewWordInput {
  lemma: string;
  pos: string;
  ipa: string;
  enDefinition: string;
  enSynonyms: string[];
  trMeaning: string;
  exampleEn: string;
  exampleTr: string;
  collocations: string[];
  inflections: string[];
  frequencyTier: number;
}

export interface AudioPayload {
  source: "cache" | "fetched" | "tts_fallback" | string;
  dataUrl?: string | null;
}

export type TabKey = "dashboard" | "study" | "curriculum" | "lexicon" | "diagnostic";
