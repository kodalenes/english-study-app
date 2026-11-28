import { useEffect, useState } from "react";
import { CheckCircle2, ChevronDown, ChevronRight, Circle, PlusCircle } from "lucide-react";
import { api } from "../lib/api";
import type { CurriculumTopic } from "../types";

interface Props {
  onRefreshGlobal: () => void;
}

const CATEGORY_LABELS: Record<string, string> = {
  grammar: "Dil Bilgisi",
  vocabulary: "Sözcük Bilgisi",
  reading_skills: "Okuma & Paragraf",
  translation: "Çeviri",
};

export function CurriculumPage({ onRefreshGlobal }: Props) {
  const [topics, setTopics] = useState<CurriculumTopic[]>([]);
  const [expandedId, setExpandedId] = useState<string | null>("conjunctions");
  const [addedMsg, setAddedMsg] = useState<string | null>(null);

  const load = async () => {
    const list = await api.getCurriculum();
    setTopics(list);
  };

  useEffect(() => {
    load();
  }, []);

  const handleToggleSubtopic = async (topicId: string, subtopicId: string) => {
    const updated = await api.toggleCurriculumSubtopic(topicId, subtopicId);
    setTopics((prev) => prev.map((t) => (t.id === updated.id ? updated : t)));
    onRefreshGlobal();
  };

  const handleAddTopicToToday = async (topic: CurriculumTopic) => {
    await api.saveDailyTask({
      topicId: topic.id,
      title: `Müfredat Çalışması: ${topic.title}`,
      description: `${topic.examQuestionNote} — alt başlık tekrarı ve çıkmış soru pratiği.`,
      taskType: "topic_study",
      estimatedMinutes: 25,
    });
    setAddedMsg(`"${topic.title}" bugünün görevlerine eklendi.`);
    setTimeout(() => setAddedMsg(null), 3000);
    onRefreshGlobal();
  };

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">YÖKDİL Fen Bilimleri Müfredatı</h1>
          <p className="mt-1 text-sm" style={{ color: "var(--text-secondary)" }}>
            ÖSYM’nin 80 soruluk resmi dağılımı ve soru ağırlıklarına göre sıralanmış konu ağacı.
          </p>
        </div>
        {addedMsg && (
          <span
            className="rounded-xl px-3 py-1.5 text-xs font-medium"
            style={{ backgroundColor: "var(--success-soft)", color: "var(--success)" }}
          >
            {addedMsg}
          </span>
        )}
      </div>

      <div className="flex flex-col gap-3">
        {topics.map((topic) => {
          const isOpen = expandedId === topic.id;
          return (
            <div key={topic.id} className="card-surface overflow-hidden">
              <div
                onClick={() => setExpandedId(isOpen ? null : topic.id)}
                className="flex cursor-pointer items-center justify-between gap-4 p-4 transition-colors"
              >
                <div className="flex items-start gap-3">
                  <div className="mt-1" style={{ color: "var(--text-muted)" }}>
                    {isOpen ? <ChevronDown size={17} /> : <ChevronRight size={17} />}
                  </div>
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-semibold">{topic.title}</span>
                      <span
                        className="rounded-full px-2 py-0.5 text-[11px] font-medium"
                        style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                      >
                        {CATEGORY_LABELS[topic.category] || topic.category}
                      </span>
                    </div>
                    <p className="mt-0.5 text-xs" style={{ color: "var(--text-muted)" }}>
                      {topic.examQuestionNote} • Tamamlanan alt başlık: {topic.completedUnits}/{topic.subtopics.length}
                    </p>
                  </div>
                </div>

                <div className="flex shrink-0 items-center gap-4">
                  <div className="w-28 text-right">
                    <div className="text-xs font-semibold">%{topic.masteryScore}</div>
                    <div
                      className="mt-1 h-1.5 w-full overflow-hidden rounded-full"
                      style={{ backgroundColor: "var(--bg-subtle)" }}
                    >
                      <div
                        className="h-full rounded-full"
                        style={{ width: `${topic.masteryScore}%`, backgroundColor: "var(--accent)" }}
                      />
                    </div>
                  </div>
                </div>
              </div>

              {isOpen && (
                <div
                  className="border-t px-5 py-4"
                  style={{ borderColor: "var(--border-subtle)", backgroundColor: "var(--bg-subtle)" }}
                >
                  <p className="mb-3 text-xs leading-relaxed" style={{ color: "var(--text-secondary)" }}>
                    {topic.description}
                  </p>

                  <div className="flex flex-col gap-2">
                    {topic.subtopics.map((sub) => (
                      <button
                        key={sub.id}
                        onClick={() => handleToggleSubtopic(topic.id, sub.id)}
                        className="flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-xs transition-colors"
                        style={{ backgroundColor: "var(--bg-surface)" }}
                      >
                        {sub.done ? (
                          <CheckCircle2 size={15} style={{ color: "var(--success)" }} className="shrink-0" />
                        ) : (
                          <Circle size={15} style={{ color: "var(--text-muted)" }} className="shrink-0" />
                        )}
                        <span className={sub.done ? "line-through opacity-70" : ""}>{sub.title}</span>
                      </button>
                    ))}
                  </div>

                  <div className="mt-3 flex justify-end">
                    <button
                      onClick={() => handleAddTopicToToday(topic)}
                      className="inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
                      style={{ backgroundColor: "var(--accent)", color: "var(--accent-text)" }}
                    >
                      <PlusCircle size={13} />
                      Bugünün Görevlerine Ekle
                    </button>
                  </div>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
