import { useState } from "react";
import {
  ArrowRight,
  CheckCircle2,
  Circle,
  Clock,
  Edit3,
  Flame,
  Plus,
  RefreshCw,
  Sparkles,
  Trash2,
} from "lucide-react";
import { api } from "../lib/api";
import type { AppSettings, DailyTask, DashboardSummary, TabKey } from "../types";

interface Props {
  summary: DashboardSummary | null;
  settings: AppSettings | null;
  onRefresh: () => void;
  onNavigate: (tab: TabKey) => void;
}

export function DashboardPage({ summary, settings, onRefresh, onNavigate }: Props) {
  const [editingId, setEditingId] = useState<number | null>(null);
  const [showAddForm, setShowAddForm] = useState(false);
  const [formTitle, setFormTitle] = useState("");
  const [formDesc, setFormDesc] = useState("");
  const [formMins, setFormMins] = useState(20);
  const [busy, setBusy] = useState(false);

  if (!summary) {
    return (
      <div className="py-20 text-center text-sm" style={{ color: "var(--text-muted)" }}>
        Çalışma verileri yükleniyor...
      </div>
    );
  }

  const startEdit = (task: DailyTask) => {
    setEditingId(task.id);
    setFormTitle(task.title);
    setFormDesc(task.description);
    setFormMins(task.estimatedMinutes);
    setShowAddForm(false);
  };

  const handleSaveTask = async () => {
    if (!formTitle.trim()) return;
    setBusy(true);
    try {
      await api.saveDailyTask({
        id: editingId ?? undefined,
        title: formTitle.trim(),
        description: formDesc.trim(),
        taskType: editingId ? "topic_study" : "custom",
        estimatedMinutes: formMins,
      });
      setEditingId(null);
      setShowAddForm(false);
      setFormTitle("");
      setFormDesc("");
      setFormMins(20);
      await onRefresh();
    } finally {
      setBusy(false);
    }
  };

  const handleToggle = async (id: number) => {
    await api.toggleDailyTask(id);
    await onRefresh();
  };

  const handleDelete = async (id: number) => {
    await api.deleteDailyTask(id);
    await onRefresh();
  };

  const handleRegenerate = async () => {
    setBusy(true);
    try {
      await api.regenerateTodayTasks();
      await onRefresh();
    } finally {
      setBusy(false);
    }
  };

  const completedTasks = summary.tasksToday.filter((t) => t.isCompleted).length;

  return (
    <div className="flex flex-col gap-6">
      {/* Header */}
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Bugünün Çalışma Planı</h1>
          <p className="mt-1 text-sm" style={{ color: "var(--text-secondary)" }}>
            YÖKDİL Fen Bilimleri • Günlük tempo: {settings?.dailyStudyMinutes ?? 45} dk
            {summary.daysUntilExam !== null && summary.daysUntilExam !== undefined
              ? ` • Sınava ${summary.daysUntilExam} gün`
              : " • Esnek takvim (sınav tarihi opsiyonel)"}
          </p>
        </div>

        <button
          onClick={() => onNavigate("study")}
          className="flex items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-semibold shadow-sm transition-opacity hover:opacity-90"
          style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
        >
          Kelime Çalışmaya Başla
          <ArrowRight size={16} />
        </button>
      </div>

      {/* Diagnostic Callout if never taken */}
      {!summary.hasTakenDiagnostic && (
        <div
          className="flex flex-wrap items-center justify-between gap-4 rounded-2xl border p-4"
          style={{
            backgroundColor: "var(--accent-soft)",
            borderColor: "var(--border-subtle)",
          }}
        >
          <div className="flex items-start gap-3">
            <Sparkles size={20} style={{ color: "var(--accent)" }} className="mt-0.5 shrink-0" />
            <div>
              <div className="text-sm font-semibold">
                Seviye Belirleme Testi ile planını kişiselleştir
              </div>
              <p className="mt-0.5 text-xs" style={{ color: "var(--text-secondary)" }}>
                24 soruluk kısa YÖKDİL Fen tanı testi, bildiğin kelime katmanlarını ve zayıf gramer
                konularını analiz edip günlük görevlerini otomatik kalibre eder.
              </p>
            </div>
          </div>
          <button
            onClick={() => onNavigate("diagnostic")}
            className="rounded-xl px-3.5 py-2 text-xs font-semibold"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
          >
            Testi Başlat (~8 dk)
          </button>
        </div>
      )}

      {/* Key Metrics */}
      <div className="grid grid-cols-2 gap-3.5 sm:grid-cols-4">
        <div className="card-surface p-4">
          <div className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
            Tekrar Bekleyen
          </div>
          <div className="mt-1.5 text-2xl font-semibold">{summary.dueWordsCount}</div>
          <div className="mt-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
            +{summary.newWordsAvailable} yeni kelime havuzda
          </div>
        </div>

        <div className="card-surface p-4">
          <div className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
            Bugün Çalışılan
          </div>
          <div className="mt-1.5 text-2xl font-semibold">{summary.reviewedToday}</div>
          <div className="mt-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
            Hedef: {settings?.dailyNewWords ?? 10} yeni/gün
          </div>
        </div>

        <div className="card-surface p-4">
          <div className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
            Hakim Olunan Kelime
          </div>
          <div className="mt-1.5 text-2xl font-semibold">
            {summary.masteredWords}{" "}
            <span className="text-sm font-normal" style={{ color: "var(--text-muted)" }}>
              / {summary.totalWords}
            </span>
          </div>
          <div className="mt-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
            FSRS kalıcı bellek
          </div>
        </div>

        <div className="card-surface p-4">
          <div className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>
            Çalışma Serisi
          </div>
          <div className="mt-1.5 flex items-center gap-1.5 text-2xl font-semibold">
            <Flame size={20} style={{ color: "var(--warn)" }} />
            {summary.streakDays} gün
          </div>
          <div className="mt-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
            Görevler: {completedTasks}/{summary.tasksToday.length}
          </div>
        </div>
      </div>

      {/* Daily Editable Tasks */}
      <section className="card-surface p-5">
        <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-base font-semibold">Günlük Görevler</h2>
            <p className="text-xs" style={{ color: "var(--text-muted)" }}>
              Algoritma tarafından varsayılan atanır; her görevi düzenleyebilir veya yeni görev ekleyebilirsin.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={handleRegenerate}
              disabled={busy}
              className="flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition-colors"
              style={{ borderColor: "var(--border-subtle)", color: "var(--text-secondary)" }}
              title="Varsayılan görevleri güncel önceliklere göre yenile"
            >
              <RefreshCw size={13} />
              Yenile
            </button>
            <button
              onClick={() => {
                setEditingId(null);
                setFormTitle("");
                setFormDesc("");
                setFormMins(20);
                setShowAddForm((v) => !v);
              }}
              className="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
            >
              <Plus size={14} />
              Görev Ekle
            </button>
          </div>
        </div>

        {(showAddForm || editingId !== null) && (
          <div
            className="mb-4 rounded-xl border p-4"
            style={{ backgroundColor: "var(--bg-subtle)", borderColor: "var(--border-subtle)" }}
          >
            <div className="mb-2 text-xs font-semibold">
              {editingId ? "Görevi Düzenle" : "Yeni Özel Görev Ekle"}
            </div>
            <div className="grid gap-2.5">
              <input
                value={formTitle}
                onChange={(e) => setFormTitle(e.target.value)}
                placeholder="Görev başlığı (örn. 2023 YÖKDİL Fen Bağlaç soruları)"
                className="w-full rounded-lg border px-3 py-2 text-sm outline-none"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              />
              <input
                value={formDesc}
                onChange={(e) => setFormDesc(e.target.value)}
                placeholder="Kısa açıklama veya hedef notu"
                className="w-full rounded-lg border px-3 py-2 text-sm outline-none"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              />
              <div className="flex flex-wrap items-center justify-between gap-2">
                <label className="flex items-center gap-2 text-xs" style={{ color: "var(--text-secondary)" }}>
                  Tahmini süre (dk):
                  <input
                    type="number"
                    min={5}
                    max={180}
                    value={formMins}
                    onChange={(e) => setFormMins(Number(e.target.value) || 15)}
                    className="w-20 rounded-lg border px-2 py-1 text-sm"
                    style={{
                      backgroundColor: "var(--bg-surface)",
                      borderColor: "var(--border-subtle)",
                      color: "var(--text-primary)",
                    }}
                  />
                </label>
                <div className="flex gap-2">
                  <button
                    onClick={() => {
                      setEditingId(null);
                      setShowAddForm(false);
                    }}
                    className="rounded-lg border px-3 py-1.5 text-xs font-medium"
                    style={{ borderColor: "var(--border-subtle)", color: "var(--text-secondary)" }}
                  >
                    İptal
                  </button>
                  <button
                    onClick={handleSaveTask}
                    disabled={busy}
                    className="rounded-lg px-3.5 py-1.5 text-xs font-semibold"
                    style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                  >
                    Kaydet
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        <div className="flex flex-col gap-2">
          {summary.tasksToday.map((task) => (
            <div
              key={task.id}
              className="group flex items-start justify-between gap-3 rounded-xl border p-3.5 transition-colors"
              style={{
                borderColor: "var(--border-subtle)",
                backgroundColor: task.isCompleted ? "var(--bg-subtle)" : "var(--bg-surface)",
                opacity: task.isCompleted ? 0.72 : 1,
              }}
            >
              <div className="flex items-start gap-3">
                <button
                  onClick={() => handleToggle(task.id)}
                  className="mt-0.5 shrink-0"
                  style={{ color: task.isCompleted ? "var(--success)" : "var(--text-muted)" }}
                >
                  {task.isCompleted ? <CheckCircle2 size={19} /> : <Circle size={19} />}
                </button>
                <div>
                  <div
                    className={`text-sm font-medium ${task.isCompleted ? "line-through" : ""}`}
                  >
                    {task.title}
                  </div>
                  {task.description && (
                    <p className="mt-0.5 text-xs" style={{ color: "var(--text-secondary)" }}>
                      {task.description}
                    </p>
                  )}
                  <div className="mt-1.5 flex items-center gap-2 text-[11px]" style={{ color: "var(--text-muted)" }}>
                    <span className="flex items-center gap-1">
                      <Clock size={12} /> {task.estimatedMinutes} dk
                    </span>
                    <span>•</span>
                    <span>{task.isDefaultGenerated ? "Önerilen görev" : "Özel/düzenlendi"}</span>
                  </div>
                </div>
              </div>

              <div className="flex items-center gap-1 opacity-60 transition-opacity group-hover:opacity-100">
                <button
                  onClick={() => startEdit(task)}
                  className="rounded-lg p-1.5 hover:opacity-80"
                  style={{ color: "var(--text-secondary)" }}
                  title="Düzenle"
                >
                  <Edit3 size={14} />
                </button>
                <button
                  onClick={() => handleDelete(task.id)}
                  className="rounded-lg p-1.5 hover:opacity-80"
                  style={{ color: "var(--danger)" }}
                  title="Sil"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          ))}
        </div>
      </section>

      {/* Top Priority Topics */}
      <section className="card-surface p-5">
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold">Algoritmanın Önceliklendirdiği Konular</h2>
          <button
            onClick={() => onNavigate("curriculum")}
            className="text-xs font-medium"
            style={{ color: "var(--accent)" }}
          >
            Tüm Müfredat →
          </button>
        </div>
        <div className="grid gap-3 sm:grid-cols-3">
          {summary.topPriorityTopics.map((topic) => (
            <div
              key={topic.id}
              className="rounded-xl border p-3.5"
              style={{ borderColor: "var(--border-subtle)", backgroundColor: "var(--bg-subtle)" }}
            >
              <div className="text-xs font-semibold leading-snug">{topic.title}</div>
              <div className="mt-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
                {topic.examQuestionNote}
              </div>
              <div className="mt-3">
                <div className="mb-1 flex justify-between text-[11px]" style={{ color: "var(--text-secondary)" }}>
                  <span>Yetkinlik</span>
                  <span>%{topic.masteryScore}</span>
                </div>
                <div className="h-1.5 w-full overflow-hidden rounded-full" style={{ backgroundColor: "var(--border-subtle)" }}>
                  <div
                    className="h-full rounded-full"
                    style={{ width: `${topic.masteryScore}%`, backgroundColor: "var(--accent)" }}
                  />
                </div>
              </div>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
