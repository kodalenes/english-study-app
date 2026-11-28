import { useEffect, useState, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  BookOpen,
  CalendarCheck,
  Compass,
  Library,
  Moon,
  Sparkles,
  Sun,
  SlidersHorizontal,
} from "lucide-react";
import { api } from "./lib/api";
import type { AppSettings, DashboardSummary, TabKey } from "./types";
import { DashboardPage } from "./pages/DashboardPage";
import { VocabStudyPage } from "./pages/VocabStudyPage";
import { CurriculumPage } from "./pages/CurriculumPage";
import { LexiconPage } from "./pages/LexiconPage";
import { DiagnosticSettingsPage } from "./pages/DiagnosticSettingsPage";

export default function App() {
  const [activeTab, setActiveTab] = useState<TabKey>("dashboard");
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => {
      setToast((prev) => (prev === msg ? null : prev));
    }, 4000);
  }, []);

  const refreshGlobal = useCallback(async () => {
    try {
      const [sum, set] = await Promise.all([
        api.getDashboardSummary(),
        api.getAppSettings(),
      ]);
      setSummary(sum);
      setSettings(set);
      document.documentElement.setAttribute("data-theme", set.theme || "light");
    } catch (err) {
      console.error("Failed to load initial state:", err);
    }
  }, []);

  useEffect(() => {
    refreshGlobal();
  }, [refreshGlobal]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen<{ entryId: number; wordLemma: string; status: string }>(
      "ai-feedback-ready",
      (event) => {
        const { wordLemma, status } = event.payload;
        if (status === "done") {
          showToast(`"${wordLemma}" cümlesi için AI geri bildirimi hazır.`);
        } else {
          showToast(`"${wordLemma}" AI değerlendirmesi tamamlanamadı.`);
        }
        refreshGlobal();
      }
    )
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      if (unlisten) unlisten();
    };
  }, [refreshGlobal, showToast]);

  const toggleTheme = async () => {
    if (!settings) return;
    const nextTheme = settings.theme === "dark" ? "light" : "dark";
    const updated = { ...settings, theme: nextTheme };
    setSettings(updated);
    document.documentElement.setAttribute("data-theme", nextTheme);
    try {
      await api.updateAppSettings(updated);
    } catch (err) {
      console.error(err);
    }
  };

  const navItems: {
    key: TabKey;
    label: string;
    icon: typeof CalendarCheck;
    badge?: number;
  }[] = [
    { key: "dashboard", label: "Bugün", icon: CalendarCheck },
    {
      key: "study",
      label: "Kelime Çalış",
      icon: BookOpen,
      badge: summary ? summary.dueWordsCount : undefined,
    },
    { key: "curriculum", label: "Müfredat & Plan", icon: Compass },
    {
      key: "lexicon",
      label: "Kelimeler & Cümleler",
      icon: Library,
      badge: summary && summary.unreadAiFeedback > 0 ? summary.unreadAiFeedback : undefined,
    },
    { key: "diagnostic", label: "Seviye & Ayarlar", icon: SlidersHorizontal },
  ];

  return (
    <div className="flex h-screen w-screen overflow-hidden">
      {/* Slim Left Navigation Rail */}
      <aside
        className="flex w-60 shrink-0 flex-col justify-between border-r px-3 py-4"
        style={{
          backgroundColor: "var(--bg-surface)",
          borderColor: "var(--border-subtle)",
        }}
      >
        <div>
          <div className="mb-6 flex items-center gap-2.5 px-2.5">
            <div
              className="flex h-8 w-8 items-center justify-center rounded-lg text-sm font-bold"
              style={{
                backgroundColor: "var(--accent)",
                color: "var(--accent-text)",
              }}
            >
              YF
            </div>
            <div>
              <div className="text-sm font-semibold leading-tight">
                YÖKDİL Fen Studio
              </div>
              <div
                className="text-[11px]"
                style={{ color: "var(--text-muted)" }}
              >
                Fen Bilimleri • FSRS
              </div>
            </div>
          </div>

          <nav className="flex flex-col gap-1">
            {navItems.map((item) => {
              const Icon = item.icon;
              const isActive = activeTab === item.key;
              return (
                <button
                  key={item.key}
                  onClick={() => setActiveTab(item.key)}
                  className="flex items-center justify-between rounded-xl px-3 py-2.5 text-left text-sm font-medium transition-colors"
                  style={{
                    backgroundColor: isActive
                      ? "var(--accent-soft)"
                      : "transparent",
                    color: isActive ? "var(--accent)" : "var(--text-secondary)",
                  }}
                >
                  <span className="flex items-center gap-2.5">
                    <Icon size={17} />
                    {item.label}
                  </span>
                  {item.badge !== undefined && item.badge > 0 && (
                    <span
                      className="rounded-full px-2 py-0.5 text-[11px] font-semibold"
                      style={{
                        backgroundColor: "var(--accent)",
                        color: "var(--accent-text)",
                      }}
                    >
                      {item.badge}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>

        <div className="flex flex-col gap-2">
          {summary && summary.pendingAiQueue > 0 && (
            <div
              className="flex items-center gap-2 rounded-xl px-3 py-2 text-xs"
              style={{
                backgroundColor: "var(--bg-subtle)",
                color: "var(--text-secondary)",
              }}
            >
              <Sparkles size={14} className="animate-pulse" />
              <span>AI kuyruğu: {summary.pendingAiQueue} cümle</span>
            </div>
          )}

          <button
            onClick={toggleTheme}
            className="flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors"
            style={{
              backgroundColor: "var(--bg-subtle)",
              color: "var(--text-secondary)",
            }}
          >
            <span className="flex items-center gap-2">
              {settings?.theme === "dark" ? (
                <Sun size={14} />
              ) : (
                <Moon size={14} />
              )}
              {settings?.theme === "dark" ? "Açık Tema" : "Koyu Tema"}
            </span>
            <span className="kbd-pill">
              {settings?.theme === "dark" ? "Light" : "Dark"}
            </span>
          </button>
        </div>
      </aside>

      {/* Main Workspace Canvas */}
      <main className="relative flex-1 overflow-y-auto px-8 py-7">
        <div className="mx-auto max-w-4xl">
          {activeTab === "dashboard" && (
            <DashboardPage
              summary={summary}
              settings={settings}
              onRefresh={refreshGlobal}
              onNavigate={setActiveTab}
            />
          )}
          {activeTab === "study" && (
            <VocabStudyPage
              settings={settings}
              onSessionProgress={refreshGlobal}
              onShowToast={showToast}
            />
          )}
          {activeTab === "curriculum" && (
            <CurriculumPage onRefreshGlobal={refreshGlobal} />
          )}
          {activeTab === "lexicon" && (
            <LexiconPage
              settings={settings}
              onRefreshGlobal={refreshGlobal}
              onShowToast={showToast}
            />
          )}
          {activeTab === "diagnostic" && (
            <DiagnosticSettingsPage
              settings={settings}
              onSettingsSaved={refreshGlobal}
              onShowToast={showToast}
            />
          )}
        </div>

        {/* Non-intrusive Toast */}
        {toast && (
          <div
            className="fixed right-6 bottom-6 z-50 flex items-center gap-2 rounded-xl px-4 py-3 text-sm font-medium shadow-lg"
            style={{
              backgroundColor: "var(--accent)",
              color: "var(--accent-text)",
            }}
          >
            <Sparkles size={15} />
            <span>{toast}</span>
          </div>
        )}
      </main>
    </div>
  );
}
