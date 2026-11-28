import { useEffect, useState, useCallback } from "react";
import {
  Download,
  Eye,
  Plus,
  Search,
  Sparkles,
  Upload,
  Volume2,
  Clock,
  CheckCircle2,
  AlertCircle,
} from "lucide-react";
import { api } from "../lib/api";
import { playWordPronunciation } from "../lib/audio";
import type { AppSettings, SentenceEntry, WordWithProgress } from "../types";

interface Props {
  settings: AppSettings | null;
  onRefreshGlobal: () => void;
  onShowToast: (msg: string) => void;
}

export function LexiconPage({ settings, onRefreshGlobal, onShowToast }: Props) {
  const [subTab, setSubTab] = useState<"words" | "sentences">("words");
  const [words, setWords] = useState<WordWithProgress[]>([]);
  const [sentences, setSentences] = useState<SentenceEntry[]>([]);
  const [search, setSearch] = useState("");
  const [posFilter, setPosFilter] = useState("all");
  const [revealedTrIds, setRevealedTrIds] = useState<Record<number, boolean>>({});

  // Add custom word modal state
  const [showAddWord, setShowAddWord] = useState(false);
  const [newLemma, setNewLemma] = useState("");
  const [newPos, setNewPos] = useState("verb");
  const [newIpa, setNewIpa] = useState("");
  const [newEnDef, setNewEnDef] = useState("");
  const [newTr, setNewTr] = useState("");
  const [newExEn, setNewExEn] = useState("");
  const [newInflections, setNewInflections] = useState("");

  // Import panel state
  const [showImport, setShowImport] = useState(false);
  const [importFormat, setImportFormat] = useState<"csv" | "json">("csv");
  const [importText, setImportText] = useState("");

  const loadWords = useCallback(async () => {
    const res = await api.listAllWords(search, posFilter);
    setWords(res);
  }, [search, posFilter]);

  const loadSentences = useCallback(async () => {
    const res = await api.getSentenceHistory(150);
    setSentences(res);
    await api.markAllAiFeedbackRead();
    onRefreshGlobal();
  }, [onRefreshGlobal]);

  useEffect(() => {
    if (subTab === "words") loadWords();
    else loadSentences();
  }, [subTab, loadWords, loadSentences]);

  const handleAddWord = async () => {
    if (!newLemma.trim() || !newEnDef.trim()) return;
    try {
      await api.addCustomWord({
        lemma: newLemma.trim(),
        pos: newPos,
        ipa: newIpa.trim(),
        enDefinition: newEnDef.trim(),
        enSynonyms: [],
        trMeaning: newTr.trim(),
        exampleEn: newExEn.trim(),
        exampleTr: "",
        collocations: [],
        inflections: newInflections
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean),
        frequencyTier: 2,
      });
      setShowAddWord(false);
      setNewLemma("");
      setNewIpa("");
      setNewEnDef("");
      setNewTr("");
      setNewExEn("");
      setNewInflections("");
      onShowToast("Yeni kelime veritabanına eklendi.");
      await loadWords();
      onRefreshGlobal();
    } catch (err) {
      onShowToast(String(err));
    }
  };

  const handleExport = async () => {
    const json = await api.exportWordsJson();
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "yokdil-fen-kelimeler.json";
    a.click();
    URL.revokeObjectURL(url);
    onShowToast("Kelime bankası JSON olarak dışa aktarıldı.");
  };

  const handleImport = async () => {
    if (!importText.trim()) return;
    try {
      const count = await api.importWordsPayload(importFormat, importText);
      onShowToast(`${count} yeni kelime başarıyla içe aktarıldı.`);
      setShowImport(false);
      setImportText("");
      await loadWords();
      onRefreshGlobal();
    } catch (err) {
      onShowToast(String(err));
    }
  };

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Kelime Bankası & Cümlelerim</h1>
          <p className="mt-1 text-sm" style={{ color: "var(--text-secondary)" }}>
            YÖKDİL Fen kelime havuzunu yönet, içe/dışa aktar ve kurduğun cümlelerin AI analizlerini incele.
          </p>
        </div>

        <div
          className="inline-flex rounded-xl p-1"
          style={{ backgroundColor: "var(--bg-subtle)" }}
        >
          <button
            onClick={() => setSubTab("words")}
            className="rounded-lg px-3.5 py-1.5 text-xs font-semibold"
            style={{
              backgroundColor: subTab === "words" ? "var(--bg-surface)" : "transparent",
              color: subTab === "words" ? "var(--text-primary)" : "var(--text-muted)",
            }}
          >
            Kelime Bankası ({words.length})
          </button>
          <button
            onClick={() => setSubTab("sentences")}
            className="rounded-lg px-3.5 py-1.5 text-xs font-semibold"
            style={{
              backgroundColor: subTab === "sentences" ? "var(--bg-surface)" : "transparent",
              color: subTab === "sentences" ? "var(--text-primary)" : "var(--text-muted)",
            }}
          >
            Cümlelerim & AI Analizi
          </button>
        </div>
      </div>

      {subTab === "words" ? (
        <>
          {/* Controls */}
          <div className="flex flex-wrap items-center justify-between gap-2.5">
            <div className="flex flex-1 items-center gap-2">
              <div
                className="flex flex-1 items-center gap-2 rounded-xl border px-3 py-2"
                style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-subtle)" }}
              >
                <Search size={15} style={{ color: "var(--text-muted)" }} />
                <input
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder="Kelime veya İngilizce tanım ara..."
                  className="w-full bg-transparent text-sm outline-none"
                />
              </div>

              <select
                value={posFilter}
                onChange={(e) => setPosFilter(e.target.value)}
                className="rounded-xl border px-3 py-2 text-sm outline-none"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="all">Tüm Türler</option>
                <option value="verb">Fiiller (Verb)</option>
                <option value="noun">İsimler (Noun)</option>
                <option value="adjective">Sıfatlar (Adj)</option>
                <option value="adverb">Zarflar (Adv)</option>
                <option value="phrasal_verb">Phrasal Verbs</option>
                <option value="conjunction">Bağlaçlar</option>
              </select>
            </div>

            <div className="flex items-center gap-2">
              <button
                onClick={() => {
                  setShowImport((v) => !v);
                  setShowAddWord(false);
                }}
                className="inline-flex items-center gap-1.5 rounded-xl border px-3 py-2 text-xs font-medium"
                style={{ borderColor: "var(--border-subtle)", color: "var(--text-secondary)" }}
              >
                <Upload size={13} /> İçe Aktar
              </button>
              <button
                onClick={handleExport}
                className="inline-flex items-center gap-1.5 rounded-xl border px-3 py-2 text-xs font-medium"
                style={{ borderColor: "var(--border-subtle)", color: "var(--text-secondary)" }}
              >
                <Download size={13} /> Dışa Aktar
              </button>
              <button
                onClick={() => {
                  setShowAddWord((v) => !v);
                  setShowImport(false);
                }}
                className="inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-semibold"
                style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
              >
                <Plus size={14} /> Kelime Ekle
              </button>
            </div>
          </div>

          {/* Add Custom Word Panel */}
          {showAddWord && (
            <div className="card-surface p-5">
              <h3 className="mb-3 text-sm font-semibold">Yeni Kelime Ekle</h3>
              <div className="grid gap-3 sm:grid-cols-3">
                <input
                  value={newLemma}
                  onChange={(e) => setNewLemma(e.target.value)}
                  placeholder="Kelime (örn. synthesize)"
                  className="rounded-lg border px-3 py-2 text-sm outline-none"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
                <select
                  value={newPos}
                  onChange={(e) => setNewPos(e.target.value)}
                  className="rounded-lg border px-3 py-2 text-sm outline-none"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                >
                  <option value="verb">verb</option>
                  <option value="noun">noun</option>
                  <option value="adjective">adjective</option>
                  <option value="adverb">adverb</option>
                  <option value="phrasal_verb">phrasal_verb</option>
                  <option value="conjunction">conjunction</option>
                </select>
                <input
                  value={newIpa}
                  onChange={(e) => setNewIpa(e.target.value)}
                  placeholder="IPA (opsiyonel, örn. /ˈsɪnθəsaɪz/)"
                  className="rounded-lg border px-3 py-2 text-sm outline-none"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
                <input
                  value={newEnDef}
                  onChange={(e) => setNewEnDef(e.target.value)}
                  placeholder="İngilizce-İngilizce tanım *"
                  className="rounded-lg border px-3 py-2 text-sm outline-none sm:col-span-2"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
                <input
                  value={newTr}
                  onChange={(e) => setNewTr(e.target.value)}
                  placeholder="Türkçe anlam (opsiyonel gizli)"
                  className="rounded-lg border px-3 py-2 text-sm outline-none"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
                <input
                  value={newExEn}
                  onChange={(e) => setNewExEn(e.target.value)}
                  placeholder="Akademik örnek cümle (EN)"
                  className="rounded-lg border px-3 py-2 text-sm outline-none sm:col-span-2"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
                <input
                  value={newInflections}
                  onChange={(e) => setNewInflections(e.target.value)}
                  placeholder="Çekimler (virgülle: synthesize, synthesized)"
                  className="rounded-lg border px-3 py-2 text-sm outline-none"
                  style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                />
              </div>
              <div className="mt-3 flex justify-end gap-2">
                <button
                  onClick={() => setShowAddWord(false)}
                  className="rounded-lg border px-3 py-1.5 text-xs"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  İptal
                </button>
                <button
                  onClick={handleAddWord}
                  className="rounded-lg px-4 py-1.5 text-xs font-semibold"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                >
                  Kaydet
                </button>
              </div>
            </div>
          )}

          {/* Import Panel */}
          {showImport && (
            <div className="card-surface p-5">
              <div className="mb-2 flex items-center justify-between">
                <h3 className="text-sm font-semibold">CSV / JSON İçe Aktarım</h3>
                <div className="flex gap-2 text-xs">
                  <button
                    onClick={() => setImportFormat("csv")}
                    className="rounded-lg px-2.5 py-1 font-medium"
                    style={{
                      backgroundColor: importFormat === "csv" ? "var(--accent-soft)" : "var(--bg-subtle)",
                      color: importFormat === "csv" ? "var(--accent)" : "var(--text-secondary)",
                    }}
                  >
                    CSV
                  </button>
                  <button
                    onClick={() => setImportFormat("json")}
                    className="rounded-lg px-2.5 py-1 font-medium"
                    style={{
                      backgroundColor: importFormat === "json" ? "var(--accent-soft)" : "var(--bg-subtle)",
                      color: importFormat === "json" ? "var(--accent)" : "var(--text-secondary)",
                    }}
                  >
                    JSON
                  </button>
                </div>
              </div>
              <p className="mb-2 text-xs" style={{ color: "var(--text-muted)" }}>
                {importFormat === "csv"
                  ? "Satır formatı: lemma,pos,ipa,enDefinition,trMeaning,exampleEn,frequencyTier"
                  : "NewWordInput dizisi (JSON array) yapıştırın."}
              </p>
              <textarea
                rows={4}
                value={importText}
                onChange={(e) => setImportText(e.target.value)}
                className="w-full rounded-xl border p-3 font-mono text-xs outline-none"
                style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
                placeholder={
                  importFormat === "csv"
                    ? 'emit,verb,/ɪˈmɪt/,"To discharge gas or radiation",yaymak,"Fuel cells emit water vapor.",1'
                    : '[{"lemma":"emit","pos":"verb","ipa":"/ɪˈmɪt/","enDefinition":"To discharge gas","enSynonyms":[],"trMeaning":"yaymak","exampleEn":"...","exampleTr":"","collocations":[],"inflections":["emit","emitted"],"frequencyTier":1}]'
                }
              />
              <div className="mt-2.5 flex justify-end gap-2">
                <button
                  onClick={() => setShowImport(false)}
                  className="rounded-lg border px-3 py-1.5 text-xs"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  Kapat
                </button>
                <button
                  onClick={handleImport}
                  className="rounded-lg px-4 py-1.5 text-xs font-semibold"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                >
                  İçe Aktar
                </button>
              </div>
            </div>
          )}

          {/* Word List */}
          <div className="flex flex-col gap-2.5">
            {words.map(({ word, progress }) => {
              const trOpen = Boolean(revealedTrIds[word.id]);
              return (
                <div key={word.id} className="card-surface p-4">
                  <div className="flex flex-wrap items-start justify-between gap-2">
                    <div>
                      <div className="flex items-center gap-2">
                        <span className="text-base font-semibold">{word.lemma}</span>
                        <span className="font-mono text-xs" style={{ color: "var(--text-muted)" }}>
                          {word.ipa}
                        </span>
                        <span
                          className="rounded-full px-2 py-0.5 text-[11px]"
                          style={{ backgroundColor: "var(--bg-subtle)", color: "var(--text-secondary)" }}
                        >
                          {word.pos}
                        </span>
                        <span
                          className="rounded-full px-2 py-0.5 text-[11px]"
                          style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                        >
                          {progress.state}
                        </span>
                      </div>
                      <p className="mt-1 text-sm" style={{ color: "var(--text-secondary)" }}>
                        {word.enDefinition}
                      </p>
                      {trOpen && (
                        <p className="mt-1 text-xs font-medium" style={{ color: "var(--warn)" }}>
                          TR: {word.trMeaning}
                        </p>
                      )}
                    </div>

                    <div className="flex items-center gap-1.5">
                      <button
                        onClick={() =>
                          playWordPronunciation(word.lemma, settings?.audioAccent || "us")
                        }
                        className="rounded-lg border p-2"
                        style={{ borderColor: "var(--border-subtle)", color: "var(--accent)" }}
                        title="Telaffuzu dinle"
                      >
                        <Volume2 size={14} />
                      </button>
                      <button
                        onClick={() =>
                          setRevealedTrIds((prev) => ({ ...prev, [word.id]: !prev[word.id] }))
                        }
                        className="rounded-lg border px-2.5 py-1.5 text-xs"
                        style={{ borderColor: "var(--border-subtle)", color: "var(--text-secondary)" }}
                      >
                        <Eye size={13} className="inline mr-1" />
                        TR
                      </button>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        </>
      ) : (
        /* Sentence History & Async AI Feedback Tab */
        <div className="flex flex-col gap-3">
          {sentences.length === 0 ? (
            <div className="card-surface p-10 text-center text-sm" style={{ color: "var(--text-muted)" }}>
              Henüz kayıtlı cümlen yok. Kelime Çalış ekranında kurduğun cümleler ve arka plan AI geri bildirimleri burada toplanır.
            </div>
          ) : (
            sentences.map((entry) => (
              <div key={entry.id} className="card-surface p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span
                      className="rounded-lg px-2.5 py-0.5 text-xs font-semibold"
                      style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                    >
                      {entry.wordLemma}
                    </span>
                    <span className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
                      Yerel Skor: {entry.localScore}/100
                    </span>
                  </div>

                  <div className="flex items-center gap-1.5 text-xs">
                    {entry.aiStatus === "queued" || entry.aiStatus === "processing" ? (
                      <span className="inline-flex items-center gap-1" style={{ color: "var(--accent)" }}>
                        <Clock size={13} className="animate-spin" /> AI değerlendiriyor...
                      </span>
                    ) : entry.aiStatus === "done" ? (
                      <span className="inline-flex items-center gap-1" style={{ color: "var(--success)" }}>
                        <CheckCircle2 size={13} /> AI Değerlendirdi
                      </span>
                    ) : entry.aiStatus === "failed" ? (
                      <span className="inline-flex items-center gap-1" style={{ color: "var(--danger)" }}>
                        <AlertCircle size={13} /> AI Hatası
                      </span>
                    ) : null}
                  </div>
                </div>

                <p className="mt-2 text-sm font-medium">“{entry.userSentence}”</p>

                {entry.aiFeedback && (
                  <div
                    className="mt-3 rounded-xl border p-3.5 text-xs"
                    style={{
                      backgroundColor: "var(--bg-subtle)",
                      borderColor: "var(--border-subtle)",
                    }}
                  >
                    <div className="mb-1.5 flex items-center gap-2 font-semibold">
                      <Sparkles size={13} style={{ color: "var(--accent)" }} />
                      <span>
                        AI Geri Bildirimi • Gramer: {entry.aiFeedback.grammarScore}/100 • Doğallık:{" "}
                        {entry.aiFeedback.naturalnessScore}/100
                      </span>
                    </div>
                    <p style={{ color: "var(--text-secondary)" }}>
                      {entry.aiFeedback.explanationTr}
                    </p>
                    <div className="mt-2 rounded-lg p-2.5" style={{ backgroundColor: "var(--bg-surface)" }}>
                      <span className="font-semibold">Akademik Öneri: </span>
                      <span>{entry.aiFeedback.correctedSentence}</span>
                    </div>
                    {entry.aiFeedback.academicTip && (
                      <p className="mt-1.5" style={{ color: "var(--accent)" }}>
                        İpucu: {entry.aiFeedback.academicTip}
                      </p>
                    )}
                  </div>
                )}

                {entry.aiError && (
                  <p className="mt-2 text-xs" style={{ color: "var(--danger)" }}>
                    {entry.aiError}
                  </p>
                )}
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
