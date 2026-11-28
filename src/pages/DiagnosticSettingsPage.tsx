import { useEffect, useState } from "react";
import { Award, CheckCircle2, Play, Save, SlidersHorizontal } from "lucide-react";
import { api } from "../lib/api";
import type { AppSettings, DiagnosticQuestion, DiagnosticResult } from "../types";

interface Props {
  settings: AppSettings | null;
  onSettingsSaved: () => void;
  onShowToast: (msg: string) => void;
}

export function DiagnosticSettingsPage({ settings, onSettingsSaved, onShowToast }: Props) {
  const [subTab, setSubTab] = useState<"diagnostic" | "settings">("diagnostic");

  // Diagnostic state
  const [questions, setQuestions] = useState<DiagnosticQuestion[]>([]);
  const [latestResult, setLatestResult] = useState<DiagnosticResult | null>(null);
  const [testActive, setTestActive] = useState(false);
  const [qIndex, setQIndex] = useState(0);
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [submitting, setSubmitting] = useState(false);

  // Settings form state
  const [examDate, setExamDate] = useState("");
  const [dailyMinutes, setDailyMinutes] = useState(45);
  const [dailyNewWords, setDailyNewWords] = useState(10);
  const [accent, setAccent] = useState("us");
  const [theme, setTheme] = useState("light");
  const [geminiKey, setGeminiKey] = useState("");
  const [aiEnabled, setAiEnabled] = useState(false);

  useEffect(() => {
    api.getDiagnosticQuestions().then(setQuestions).catch(console.error);
    api.getLatestDiagnosticResult().then(setLatestResult).catch(console.error);
  }, []);

  useEffect(() => {
    if (!settings) return;
    setExamDate(settings.examDate ?? "");
    setDailyMinutes(settings.dailyStudyMinutes);
    setDailyNewWords(settings.dailyNewWords);
    setAccent(settings.audioAccent);
    setTheme(settings.theme);
    setGeminiKey(settings.geminiApiKey);
    setAiEnabled(settings.aiFeedbackEnabled);
  }, [settings]);

  const handleSelectOption = (questionId: string, optionIdx: number) => {
    setAnswers((prev) => ({ ...prev, [questionId]: optionIdx }));
  };

  const handleFinishDiagnostic = async () => {
    setSubmitting(true);
    try {
      const payload = questions.map((q) => ({
        questionId: q.id,
        selectedIndex: answers[q.id] ?? null,
      }));
      const res = await api.submitDiagnosticTest(payload);
      setLatestResult(res);
      setTestActive(false);
      onSettingsSaved();
      onShowToast("Seviye testi tamamlandı; müfredat önceliklerin ve günlük görevlerin kalibre edildi.");
    } finally {
      setSubmitting(false);
    }
  };

  const handleSaveSettings = async () => {
    const updated: AppSettings = {
      examDate: examDate.trim() ? examDate.trim() : null,
      dailyStudyMinutes: dailyMinutes,
      dailyNewWords: dailyNewWords,
      theme,
      audioAccent: accent,
      geminiApiKey: geminiKey.trim(),
      aiFeedbackEnabled: aiEnabled,
    };
    await api.updateAppSettings(updated);
    onSettingsSaved();
    onShowToast("Ayarlar kaydedildi.");
  };

  const currentQ = questions[qIndex];

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Seviye Belirleme & Ayarlar</h1>
          <p className="mt-1 text-sm" style={{ color: "var(--text-secondary)" }}>
            YÖKDİL Fen tanı testi ile algoritmayı kalibre et veya çalışma tercihlerini düzenle.
          </p>
        </div>

        <div className="inline-flex rounded-xl p-1" style={{ backgroundColor: "var(--bg-subtle)" }}>
          <button
            onClick={() => setSubTab("diagnostic")}
            className="rounded-lg px-3.5 py-1.5 text-xs font-semibold"
            style={{
              backgroundColor: subTab === "diagnostic" ? "var(--bg-surface)" : "transparent",
              color: subTab === "diagnostic" ? "var(--text-primary)" : "var(--text-muted)",
            }}
          >
            Seviye Belirleme Testi
          </button>
          <button
            onClick={() => setSubTab("settings")}
            className="rounded-lg px-3.5 py-1.5 text-xs font-semibold"
            style={{
              backgroundColor: subTab === "settings" ? "var(--bg-surface)" : "transparent",
              color: subTab === "settings" ? "var(--text-primary)" : "var(--text-muted)",
            }}
          >
            Uygulama Ayarları
          </button>
        </div>
      </div>

      {subTab === "diagnostic" ? (
        testActive && currentQ ? (
          <div className="card-surface p-6">
            <div className="mb-4 flex items-center justify-between text-xs" style={{ color: "var(--text-muted)" }}>
              <span>
                Soru {qIndex + 1} / {questions.length} •{" "}
                {currentQ.section === "vocab" ? `Kelime Katmanı (Tier ${currentQ.tier})` : "Gramer & Okuma Mantığı"}
              </span>
              <span>Yanıtlanan: {Object.keys(answers).length}/{questions.length}</span>
            </div>

            <div className="mb-5 h-1.5 w-full overflow-hidden rounded-full" style={{ backgroundColor: "var(--bg-subtle)" }}>
              <div
                className="h-full rounded-full transition-all"
                style={{
                  width: `${((qIndex + 1) / questions.length) * 100}%`,
                  backgroundColor: "var(--accent)",
                }}
              />
            </div>

            <p className="text-base font-medium leading-relaxed">{currentQ.prompt}</p>

            <div className="mt-4 flex flex-col gap-2.5">
              {currentQ.options.map((opt, idx) => {
                const selected = answers[currentQ.id] === idx;
                return (
                  <button
                    key={idx}
                    onClick={() => handleSelectOption(currentQ.id, idx)}
                    className="flex items-center gap-3 rounded-xl border px-4 py-3 text-left text-sm transition-colors"
                    style={{
                      borderColor: selected ? "var(--accent)" : "var(--border-subtle)",
                      backgroundColor: selected ? "var(--accent-soft)" : "var(--bg-surface)",
                      color: "var(--text-primary)",
                    }}
                  >
                    <span className="kbd-pill">{String.fromCharCode(65 + idx)}</span>
                    <span>{opt}</span>
                  </button>
                );
              })}
            </div>

            <div className="mt-6 flex items-center justify-between">
              <button
                disabled={qIndex === 0}
                onClick={() => setQIndex((i) => Math.max(0, i - 1))}
                className="rounded-xl border px-4 py-2 text-xs font-medium disabled:opacity-40"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                ← Önceki
              </button>

              {qIndex + 1 < questions.length ? (
                <button
                  onClick={() => setQIndex((i) => i + 1)}
                  className="rounded-xl px-4 py-2 text-xs font-semibold"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                >
                  Sonraki →
                </button>
              ) : (
                <button
                  disabled={submitting}
                  onClick={handleFinishDiagnostic}
                  className="inline-flex items-center gap-1.5 rounded-xl px-5 py-2 text-xs font-semibold"
                  style={{ backgroundColor: "var(--success)", color: "#fff" }}
                >
                  <CheckCircle2 size={14} />
                  {submitting ? "Hesaplanıyor..." : "Testi Bitir ve Planı Kalibre Et"}
                </button>
              )}
            </div>
          </div>
        ) : (
          <div className="flex flex-col gap-4">
            <div className="card-surface p-6">
              <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                  <h2 className="text-base font-semibold">YÖKDİL Fen Çok Boyutlu Tanı Testi (24 Soru)</h2>
                  <p className="mt-1 text-xs leading-relaxed" style={{ color: "var(--text-secondary)" }}>
                    12 kademeli kelime sorusu (Tier 1–3 ve Phrasal Verbs) + 12 YÖKDİL Fen gramer, çeviri ve okuma sorusu içerir.
                    Sonuçlarına göre bildiğin kelime katmanları ileri tarihe alınır, zayıf müfredat konuları öne çekilir.
                  </p>
                </div>
                <button
                  onClick={() => {
                    setAnswers({});
                    setQIndex(0);
                    setTestActive(true);
                  }}
                  className="inline-flex items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-semibold"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                >
                  <Play size={15} />
                  {latestResult ? "Testi Yeniden Uygula" : "Testi Başlat"}
                </button>
              </div>
            </div>

            {latestResult && (
              <div className="card-surface p-6">
                <div className="mb-4 flex items-center gap-2">
                  <Award size={19} style={{ color: "var(--accent)" }} />
                  <h3 className="text-base font-semibold">Son Tanı Raporu</h3>
                </div>

                <div className="grid gap-3 sm:grid-cols-3">
                  <div className="rounded-xl p-3.5" style={{ backgroundColor: "var(--bg-subtle)" }}>
                    <div className="text-xs" style={{ color: "var(--text-muted)" }}>Genel Başarı</div>
                    <div className="mt-1 text-2xl font-bold">%{latestResult.overallScore}</div>
                    <div className="text-xs" style={{ color: "var(--accent)" }}>{latestResult.estimatedBand}</div>
                  </div>
                  <div className="rounded-xl p-3.5" style={{ backgroundColor: "var(--bg-subtle)" }}>
                    <div className="text-xs" style={{ color: "var(--text-muted)" }}>Önerilen Günlük Yeni Kelime</div>
                    <div className="mt-1 text-2xl font-bold">{latestResult.recommendedDailyWords}</div>
                    <div className="text-xs" style={{ color: "var(--text-secondary)" }}>
                      Biliniyor olarak atlanan: {latestResult.wordsMarkedKnown}
                    </div>
                  </div>
                  <div className="rounded-xl p-3.5" style={{ backgroundColor: "var(--bg-subtle)" }}>
                    <div className="text-xs" style={{ color: "var(--text-muted)" }}>Öncelikli Odak Konuları</div>
                    <ul className="mt-1.5 flex flex-col gap-0.5 text-xs font-medium">
                      {latestResult.priorityTopics.map((t) => (
                        <li key={t}>• {t}</li>
                      ))}
                    </ul>
                  </div>
                </div>

                <div className="mt-5">
                  <div className="mb-2 text-xs font-semibold">Konu Bazlı Yetkinlik Dağılımı</div>
                  <div className="grid gap-2 sm:grid-cols-2">
                    {latestResult.topicScores.map((ts) => (
                      <div
                        key={ts.topicId}
                        className="flex items-center justify-between rounded-xl border px-3 py-2 text-xs"
                        style={{ borderColor: "var(--border-subtle)" }}
                      >
                        <span className="truncate pr-2">{ts.title}</span>
                        <span className="font-semibold">
                          %{ts.score} ({ts.correct}/{ts.total})
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            )}
          </div>
        )
      ) : (
        /* Settings Tab */
        <div className="card-surface p-6">
          <div className="mb-4 flex items-center gap-2">
            <SlidersHorizontal size={17} style={{ color: "var(--accent)" }} />
            <h2 className="text-base font-semibold">Çalışma ve Uygulama Tercihleri</h2>
          </div>

          <div className="grid gap-4 sm:grid-cols-2">
            <div>
              <label className="mb-1 block text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                Hedef Sınav Tarihi (Opsiyonel — boş bırakılabilir)
              </label>
              <input
                type="date"
                value={examDate}
                onChange={(e) => setExamDate(e.target.value)}
                className="w-full rounded-xl border px-3 py-2 text-sm outline-none"
                style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
              />
            </div>

            <div>
              <label className="mb-1 block text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                Günlük Çalışma Süresi (Dakika)
              </label>
              <input
                type="number"
                min={15}
                max={240}
                value={dailyMinutes}
                onChange={(e) => setDailyMinutes(Number(e.target.value) || 45)}
                className="w-full rounded-xl border px-3 py-2 text-sm outline-none"
                style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
              />
            </div>

            <div>
              <label className="mb-1 block text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                Günlük Yeni Kelime Hedefi
              </label>
              <input
                type="number"
                min={3}
                max={50}
                value={dailyNewWords}
                onChange={(e) => setDailyNewWords(Number(e.target.value) || 10)}
                className="w-full rounded-xl border px-3 py-2 text-sm outline-none"
                style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
              />
            </div>

            <div>
              <label className="mb-1 block text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                Telaffuz Aksanı
              </label>
              <select
                value={accent}
                onChange={(e) => setAccent(e.target.value)}
                className="w-full rounded-xl border px-3 py-2 text-sm outline-none"
                style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
              >
                <option value="us">Amerikan İngilizcesi (US)</option>
                <option value="uk">İngiliz İngilizcesi (UK)</option>
              </select>
            </div>
          </div>

          <hr className="my-5" style={{ borderColor: "var(--border-subtle)" }} />

          <div>
            <div className="mb-2 flex items-center justify-between">
              <div>
                <div className="text-sm font-semibold">Opsiyonel Asenkron AI Cümle Geri Bildirimi (Gemini)</div>
                <p className="text-xs" style={{ color: "var(--text-muted)" }}>
                  Aktif edildiğinde kurduğun cümleler seni bekletmeden arka planda değerlendirilir. Anahtar sadece yerel SQLite’da saklanır.
                </p>
              </div>
              <input
                type="checkbox"
                checked={aiEnabled}
                onChange={(e) => setAiEnabled(e.target.checked)}
                className="h-4 w-4 accent-[var(--accent)]"
              />
            </div>
            <input
              type="password"
              value={geminiKey}
              onChange={(e) => setGeminiKey(e.target.value)}
              placeholder="Gemini API Anahtarı (opsiyonel, AIza...)"
              className="mt-2 w-full rounded-xl border px-3 py-2 text-sm outline-none"
              style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
            />
          </div>

          <div className="mt-6 flex justify-end">
            <button
              onClick={handleSaveSettings}
              className="inline-flex items-center gap-1.5 rounded-xl px-5 py-2.5 text-sm font-semibold"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
            >
              <Save size={15} />
              Ayarları Kaydet
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
