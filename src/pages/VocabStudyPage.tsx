import { useEffect, useState, useCallback, useRef } from "react";
import {
  CheckCircle2,
  Eye,
  EyeOff,
  Send,
  Sparkles,
  Volume2,
  AlertTriangle,
  XCircle,
  RefreshCw,
} from "lucide-react";
import { api } from "../lib/api";
import { playWordPronunciation } from "../lib/audio";
import type { AppSettings, LocalValidationResult, StudyCard } from "../types";

interface Props {
  settings: AppSettings | null;
  onSessionProgress: () => void;
  onShowToast: (msg: string) => void;
}

const POS_LABELS: Record<string, string> = {
  verb: "Fiil (Verb)",
  noun: "İsim (Noun)",
  adjective: "Sıfat (Adj)",
  adverb: "Zarf (Adv)",
  phrasal_verb: "Phrasal Verb",
  conjunction: "Bağlaç / Yapı",
};

export function VocabStudyPage({ settings, onSessionProgress, onShowToast }: Props) {
  const [cards, setCards] = useState<StudyCard[]>([]);
  const [index, setIndex] = useState(0);
  const [loading, setLoading] = useState(true);

  const [showDetails, setShowDetails] = useState(true);
  const [showTurkish, setShowTurkish] = useState(false);
  const [audioBadge, setAudioBadge] = useState<string | null>(null);

  const [sentence, setSentence] = useState("");
  const [validation, setValidation] = useState<LocalValidationResult | null>(null);
  const [sentenceSubmitted, setSentenceSubmitted] = useState(false);
  const [queuedNotice, setQueuedNotice] = useState(false);

  const inputRef = useRef<HTMLTextAreaElement | null>(null);

  const loadQueue = useCallback(async () => {
    setLoading(true);
    try {
      const q = await api.getStudyQueue(20);
      setCards(q);
      setIndex(0);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadQueue();
  }, [loadQueue]);

  const current = cards[index] ?? null;

  const resetCardUi = useCallback(() => {
    setShowTurkish(false);
    setShowDetails(true);
    setSentence("");
    setValidation(null);
    setSentenceSubmitted(false);
    setQueuedNotice(false);
    setAudioBadge(null);
  }, []);

  const handlePlayAudio = useCallback(async () => {
    if (!current) return;
    const src = await playWordPronunciation(current.word.lemma, settings?.audioAccent || "us");
    setAudioBadge(src === "cache" ? "Önbellek MP3" : src === "fetched" ? "MP3 Önbelleklendi" : "Offline TTS");
  }, [current, settings?.audioAccent]);

  const handleCheckAndSaveSentence = useCallback(async () => {
    if (!current || !sentence.trim()) return;
    const wantsAi = Boolean(settings?.aiFeedbackEnabled && settings?.geminiApiKey.trim());
    const res = await api.submitUserSentence(current.word.id, sentence.trim(), wantsAi);
    setValidation(res.validation);
    setSentenceSubmitted(true);
    setQueuedNotice(res.queuedForAi);
    if (res.queuedForAi) {
      onShowToast(`"${current.word.lemma}" cümlesi arka planda AI kuyruğuna alındı — çalışmaya devam edebilirsin.`);
    }
    onSessionProgress();
  }, [current, sentence, settings, onShowToast, onSessionProgress]);

  const handleRate = useCallback(
    async (rating: number) => {
      if (!current) return;
      await api.submitWordReview(current.word.id, rating);
      onSessionProgress();
      if (index + 1 < cards.length) {
        setIndex((i) => i + 1);
        resetCardUi();
      } else {
        setCards([]);
        resetCardUi();
      }
    },
    [current, index, cards.length, onSessionProgress, resetCardUi]
  );

  // Keyboard shortcuts (ignored when typing inside textarea/input)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      const isTyping = tag === "TEXTAREA" || tag === "INPUT";

      if (isTyping) {
        if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
          e.preventDefault();
          handleCheckAndSaveSentence();
        }
        return;
      }

      if (!current) return;
      if (e.key === "r" || e.key === "R") {
        e.preventDefault();
        handlePlayAudio();
      } else if (e.key === "t" || e.key === "T") {
        e.preventDefault();
        setShowTurkish((v) => !v);
      } else if (e.key === " ") {
        e.preventDefault();
        setShowDetails((v) => !v);
      } else if (["1", "2", "3", "4"].includes(e.key)) {
        e.preventDefault();
        handleRate(Number(e.key));
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [current, handlePlayAudio, handleRate, handleCheckAndSaveSentence]);

  if (loading) {
    return (
      <div className="py-24 text-center text-sm" style={{ color: "var(--text-muted)" }}>
        Günlük kelime oturumu hazırlanıyor...
      </div>
    );
  }

  if (!current) {
    return (
      <div className="card-surface mx-auto max-w-xl p-10 text-center">
        <CheckCircle2 size={40} className="mx-auto mb-3" style={{ color: "var(--success)" }} />
        <h2 className="text-xl font-semibold">Bugünkü Kelime Oturumu Tamamlandı</h2>
        <p className="mt-2 text-sm" style={{ color: "var(--text-secondary)" }}>
          Tüm tekrar bekleyen ve günlük yeni YÖKDİL Fen kelimelerini bitirdin.
        </p>
        <button
          onClick={loadQueue}
          className="mt-5 inline-flex items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-semibold"
          style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
        >
          <RefreshCw size={15} />
          Yeni Paket Yükle
        </button>
      </div>
    );
  }

  const { word, progress } = current;

  return (
    <div className="flex flex-col gap-5">
      {/* Top Progress Strip */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Kelime Çalışma Oturumu</h1>
          <p className="text-xs" style={{ color: "var(--text-muted)" }}>
            Kart {index + 1} / {cards.length} • Durum: {progress.state} • Tier {word.frequencyTier}
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2 text-xs" style={{ color: "var(--text-muted)" }}>
          <span><span className="kbd-pill">R</span> Telaffuz</span>
          <span><span className="kbd-pill">T</span> Türkçe</span>
          <span><span className="kbd-pill">1-4</span> Puanla</span>
        </div>
      </div>

      {/* Main Word Card */}
      <div className="card-surface p-6">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <div className="flex flex-wrap items-center gap-2.5">
              <h2 className="text-3xl font-bold tracking-tight">{word.lemma}</h2>
              <span
                className="rounded-full px-2.5 py-0.5 text-xs font-medium"
                style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
              >
                {POS_LABELS[word.pos] || word.pos}
              </span>
              <span
                className="rounded-full px-2.5 py-0.5 text-xs font-medium"
                style={{ backgroundColor: "var(--bg-subtle)", color: "var(--text-secondary)" }}
              >
                {word.frequencyTier === 1
                  ? "Çok Yüksek Frekans"
                  : word.frequencyTier === 2
                  ? "Fen Çekirdek"
                  : "İleri Akademik"}
              </span>
            </div>

            <div className="mt-2 flex items-center gap-3">
              {word.ipa && (
                <span className="font-mono text-sm" style={{ color: "var(--text-muted)" }}>
                  {word.ipa}
                </span>
              )}
              <button
                onClick={handlePlayAudio}
                className="inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition-colors"
                style={{ borderColor: "var(--border-subtle)", color: "var(--text-primary)" }}
              >
                <Volume2 size={14} style={{ color: "var(--accent)" }} />
                Dinle
                {audioBadge && (
                  <span className="text-[10px]" style={{ color: "var(--text-muted)" }}>
                    ({audioBadge})
                  </span>
                )}
              </button>
            </div>
          </div>

          {/* Optional Turkish Toggle */}
          <button
            onClick={() => setShowTurkish((v) => !v)}
            className="inline-flex items-center gap-1.5 rounded-xl border px-3 py-2 text-xs font-medium transition-colors"
            style={{
              borderColor: "var(--border-subtle)",
              backgroundColor: showTurkish ? "var(--warn-soft)" : "var(--bg-subtle)",
              color: showTurkish ? "var(--warn)" : "var(--text-secondary)",
            }}
          >
            {showTurkish ? <EyeOff size={14} /> : <Eye size={14} />}
            {showTurkish ? "Türkçeyi Gizle" : "Türkçe Anlama Bak"}
            <span className="kbd-pill">T</span>
          </button>
        </div>

        {/* Default English-English Definition */}
        {showDetails && (
          <div className="mt-5 flex flex-col gap-4">
            <div
              className="rounded-xl p-4"
              style={{ backgroundColor: "var(--bg-subtle)" }}
            >
              <div className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                English Definition (Default)
              </div>
              <p className="mt-1.5 text-base leading-relaxed">{word.enDefinition}</p>

              {word.enSynonyms.length > 0 && (
                <div className="mt-3 flex flex-wrap items-center gap-1.5">
                  <span className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
                    Synonyms:
                  </span>
                  {word.enSynonyms.map((syn) => (
                    <span
                      key={syn}
                      className="rounded-md px-2 py-0.5 text-xs"
                      style={{ backgroundColor: "var(--bg-surface)", color: "var(--text-secondary)" }}
                    >
                      {syn}
                    </span>
                  ))}
                </div>
              )}
            </div>

            {/* Optional Turkish Meaning (Hidden by default) */}
            {showTurkish && (
              <div
                className="rounded-xl border px-4 py-3 text-sm"
                style={{
                  backgroundColor: "var(--warn-soft)",
                  borderColor: "var(--border-subtle)",
                }}
              >
                <span className="font-semibold">Türkçe Karşılık: </span>
                <span>{word.trMeaning}</span>
                {word.exampleTr && (
                  <p className="mt-1 text-xs" style={{ color: "var(--text-secondary)" }}>
                    Örnek çeviri: {word.exampleTr}
                  </p>
                )}
              </div>
            )}

            {/* Academic Fen Example & Collocations */}
            <div className="grid gap-3 sm:grid-cols-3">
              <div
                className="rounded-xl border p-3.5 sm:col-span-2"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <div className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                  YÖKDİL Fen Bağlam Örneği
                </div>
                <p className="mt-1.5 text-sm leading-relaxed">{word.exampleEn}</p>
              </div>

              <div
                className="rounded-xl border p-3.5"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <div className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                  Eşdizimler (Collocations)
                </div>
                <ul className="mt-1.5 flex flex-col gap-1 text-xs" style={{ color: "var(--text-secondary)" }}>
                  {word.collocations.length > 0 ? (
                    word.collocations.map((col) => <li key={col}>• {col}</li>)
                  ) : (
                    <li>• {word.lemma}</li>
                  )}
                </ul>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Sentence Production + Instant Local Validator + Non-blocking AI Queue */}
      <div className="card-surface p-5">
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
          <div className="text-sm font-semibold">
            Kendi Cümleni Kur <span className="font-normal" style={{ color: "var(--text-muted)" }}>({word.lemma})</span>
          </div>
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>
            {settings?.aiFeedbackEnabled && settings?.geminiApiKey.trim()
              ? "Anlık yerel kontrol + bekletmeyen arka plan AI değerlendirmesi aktif"
              : "Anlık tutarlı yerel kontrol (AI için Ayarlar'dan API anahtarı ekleyebilirsin)"}
          </span>
        </div>

        <textarea
          ref={inputRef}
          rows={2}
          value={sentence}
          onChange={(e) => {
            setSentence(e.target.value);
            if (sentenceSubmitted) setSentenceSubmitted(false);
          }}
          placeholder={`"${word.lemma}" kelimesini kullanarak kendi İngilizce akademik cümleni yaz... (Ctrl+Enter ile kontrol et)`}
          className="w-full resize-none rounded-xl border p-3 text-sm outline-none"
          style={{
            backgroundColor: "var(--bg-subtle)",
            borderColor: "var(--border-subtle)",
            color: "var(--text-primary)",
          }}
        />

        <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2">
          <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
            Kabul edilen çekimler: {word.inflections.slice(0, 5).join(", ") || word.lemma}
          </span>
          <button
            onClick={handleCheckAndSaveSentence}
            disabled={!sentence.trim()}
            className="inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold transition-opacity disabled:opacity-40"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
          >
            <Send size={13} />
            Kontrol Et ve Kaydet
          </button>
        </div>

        {/* Instant Deterministic Local Validation Output */}
        {validation && (
          <div
            className="mt-3 rounded-xl border p-3.5"
            style={{
              backgroundColor: "var(--bg-subtle)",
              borderColor: "var(--border-subtle)",
            }}
          >
            <div className="mb-2 flex items-center justify-between">
              <span className="text-xs font-semibold">
                Yerel Kontrol Skoru: {validation.score} / 100
              </span>
              {queuedNotice && (
                <span
                  className="inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[11px] font-medium"
                  style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                >
                  <Sparkles size={11} /> AI kuyruğunda (beklemeden devam edebilirsin)
                </span>
              )}
            </div>
            <div className="grid gap-1.5 sm:grid-cols-2">
              {validation.checks.map((chk) => (
                <div key={chk.id} className="flex items-start gap-2 text-xs">
                  {chk.severity === "pass" ? (
                    <CheckCircle2 size={14} className="mt-0.5 shrink-0" style={{ color: "var(--success)" }} />
                  ) : chk.severity === "warn" ? (
                    <AlertTriangle size={14} className="mt-0.5 shrink-0" style={{ color: "var(--warn)" }} />
                  ) : (
                    <XCircle size={14} className="mt-0.5 shrink-0" style={{ color: "var(--danger)" }} />
                  )}
                  <div>
                    <span className="font-medium">{chk.label}: </span>
                    <span style={{ color: "var(--text-secondary)" }}>{chk.detail}</span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* FSRS Rating Footer */}
      <div className="card-surface p-4">
        <div className="mb-2.5 text-center text-xs font-medium" style={{ color: "var(--text-muted)" }}>
          Bu kelimeyi ne kadar rahat hatırladın? (FSRS sonraki tekrarı otomatik planlar)
        </div>
        <div className="grid grid-cols-4 gap-2.5">
          {[
            { rating: 1, label: "Tekrar", sub: "~15 dk", color: "var(--danger)", bg: "var(--danger-soft)" },
            { rating: 2, label: "Zor", sub: "~12 saat", color: "var(--warn)", bg: "var(--warn-soft)" },
            { rating: 3, label: "İyi", sub: "FSRS normal", color: "var(--accent)", bg: "var(--accent-soft)" },
            { rating: 4, label: "Kolay", sub: "Uzun aralık", color: "var(--success)", bg: "var(--success-soft)" },
          ].map((btn) => (
            <button
              key={btn.rating}
              onClick={() => handleRate(btn.rating)}
              className="flex flex-col items-center rounded-xl border px-3 py-2.5 transition-transform active:scale-98"
              style={{
                borderColor: "var(--border-subtle)",
                backgroundColor: btn.bg,
                color: btn.color,
              }}
            >
              <span className="text-sm font-semibold">
                {btn.label} <span className="kbd-pill ml-1">{btn.rating}</span>
              </span>
              <span className="mt-0.5 text-[11px] opacity-80">{btn.sub}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
