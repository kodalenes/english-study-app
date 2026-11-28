import { api } from "./api";

let activeAudio: HTMLAudioElement | null = null;

/**
 * Plays pronunciation via hybrid pipeline:
 * 1. Rust local MP3 disk cache / Free Dictionary API fetch
 * 2. Instant offline Windows Web Speech API fallback
 */
export async function playWordPronunciation(
  word: string,
  accent: string = "us"
): Promise<"cache" | "fetched" | "tts_fallback"> {
  try {
    if (activeAudio) {
      activeAudio.pause();
      activeAudio = null;
    }
    const payload = await api.getWordPronunciation(word);
    if (payload.dataUrl) {
      const audio = new Audio(payload.dataUrl);
      activeAudio = audio;
      await audio.play();
      return payload.source === "cache" ? "cache" : "fetched";
    }
  } catch {
    // Fall through to instant offline TTS
  }

  speakOfflineTts(word, accent);
  return "tts_fallback";
}

export function speakOfflineTts(text: string, accent: string = "us") {
  if (typeof window === "undefined" || !("speechSynthesis" in window)) return;
  window.speechSynthesis.cancel();
  const utter = new SpeechSynthesisUtterance(text);
  utter.lang = accent.toLowerCase() === "uk" ? "en-GB" : "en-US";
  utter.rate = 0.92;
  const voices = window.speechSynthesis.getVoices();
  const preferred = voices.find((v) =>
    v.lang.toLowerCase().startsWith(utter.lang.toLowerCase())
  );
  if (preferred) utter.voice = preferred;
  window.speechSynthesis.speak(utter);
}
