# YÖKDİL Fen Studio — Uygulama Geliştirme Planı (Implementation Plan)

## 1. Hedef ve Kapsam (Goal Description)
**YÖKDİL Fen Bilimleri** sınavına hazırlanan kullanıcı için sıfırdan, çok hızlı açılan, düşük kaynak tüketen, göz yormayan ve tamamen yerel çalışan bir masaüstü çalışma uygulaması (**YÖKDİL Fen Studio**) geliştirilecektir.

Uygulama, ÖSYM’nin 80 soruluk YÖKDİL Fen Bilimleri formatı ve çıkmış soru/kelime analizleri temel alınarak şu çekirdek yetenekleri birleştirir:
- **Günlük Çıkmış Kelime Öğretimi (FSRS):** Varsayılan olarak **İngilizce–İngilizce** tanım, eşdizim (collocation) ve Fen Bilimleri akademik örnek cümlesi gösterir; **Türkçe karşılık** opsiyoneldir (gizli başlar, tek tıkla veya `T` tuşuyla açılır).
- **Hibrit Telaffuz & Yerel Önbellek:** Her kelimenin **IPA** fonetik yazılışını gösterir. İlk oynatmada gerçek insan telaffuzu (US/UK MP3) çekilip diske önbelleklenir; çevrimdışı durumlarda veya kayıt yoksa anında Windows yerleşik TTS devreye girer.
- **Cümle Kurma + Tutarlı Yerel Kontrol + Bekletmeyen Asenkron AI Kuyruğu:** Kullanıcı öğrendiği kelimeyle kendi cümlesini yazar. **Anlık ve tutarlı yerel doğrulayıcı** (kelimenin tüm çekim/türev formlarını ve cümle yapısını kontrol eden motor) anında sonuç verir; kullanıcı bekletilmeden sonraki kelimeye geçebilir. Ayarlardan opsiyonel Gemini API anahtarı girilmişse cümle arka planda asenkron olarak değerlendirilir ve sonuç hazır olduğunda rozet/bildirimle sunulur.
- **Yetkin Seviye Belirleme Testi (Diagnostic Placement):** İlk açılışta (veya istenildiğinde) kelime katmanlarını ve YÖKDİL Fen gramer/okuma becerilerini ölçerek bilinen kelimeleri kalibre eder ve zayıf konuların öncelik katsayısını belirler.
- **YÖKDİL Müfredat Listesi & Dinamik Görev Planlayıcı:** YÖKDİL Fen müfredatını ÖSYM soru ağırlıklarına göre listeler. Sınav tarihi henüz net olmadığı için günlük çalışma süresi/temposuna göre (tarih girildiğinde ise kalan güne göre) her gün varsayılan görevler atar; tüm görevler kullanıcı tarafından düzenlenebilir, eklenebilir veya ertelenebilir.

> [!IMPORTANT]
> **Proje Dizini:** Aktif bir çalışma alanı (workspace) tanımlı olmadığı için proje `C:\Users\m0dY\.gemini\antigravity\scratch\yokdil-fen-studio` dizininde oluşturulacaktır. Kurulum sonrasında bu klasörü aktif workspace olarak açmanız önerilir.

---

## 2. Sistem Mimarisi (Architecture Overview)

Sistemde **Node.js v26.13.1**, **Rust 1.100.0** ve **Edge WebView2 158** halihazırda kurulu olduğu için masaüstü iskeleti olarak **Tauri v2 + React/TypeScript + Tailwind CSS + SQLite (`rusqlite`)** kullanılacaktır.

```mermaid
flowchart TD
    subgraph Frontend ["Frontend (React + TypeScript + Tailwind CSS)"]
        UI["Sıcak Minimalist UI (Açık/Koyu Tema)"]
        KB["Klavye Kısayol Motoru (Space, 1-4, R, T)"]
        TTS["Offline Web Speech TTS Fallback"]
        UI --> IPC
        KB --> UI
    end

    subgraph IPC ["Tauri v2 IPC (invoke / emit)"]
    end

    subgraph Backend ["Rust Backend (Native Speed)"]
        DB[("SQLite (WAL Mode, rusqlite)")]
        FSRS["FSRS-5 Aralıklı Tekrar Motoru"]
        DIAG["Seviye Belirleme & Kalibrasyon Motoru"]
        PLAN["Dinamik Müfredat & Görev Planlayıcı"]
        VAL["Tutarlı Yerel Cümle Doğrulayıcı"]
        AUDIO["Hibrit Ses & Disk Önbellek Servisi"]
        AIQ["Asenkron AI Kuyruk İşçisi (tokio)"]

        IPC --> FSRS
        IPC --> DIAG
        IPC --> PLAN
        IPC --> VAL
        IPC --> AUDIO
        IPC --> AIQ

        FSRS --> DB
        DIAG --> DB
        PLAN --> DB
        VAL --> DB
        AIQ --> DB
    end

    AUDIO -. "İlk Oynatma (MP3 Cache)" .-> DICT["Free Dictionary API"]
    AIQ -. "Opsiyonel / Non-Blocking" .-> GEMINI["Gemini API"]
    AIQ -- "ai-feedback-ready event" --> UI
```

---

## 3. Veritabanı Şeması (SQLite — `src-tauri/src/db/schema.sql`)

Tüm veriler yerel SQLite veritabanında (`%APPDATA%/yokdil-fen-studio/study.db`) tutulacaktır:

1. **`words`**:
   - `id`, `lemma`, `pos` (`verb | noun | adjective | adverb | phrasal_verb | conjunction`)
   - `ipa`, `en_definition`, `en_synonyms_json`, `tr_meaning` *(UI'da varsayılan gizli)*
   - `example_en`, `example_tr`, `collocations_json`
   - `inflections_json` *(yerel cümle kontrolü için tüm çekim/türev listesi, örn: `["undergo","undergoes","underwent","undergone","undergoing"]`)*
   - `frequency_tier` (`1`: Çekirdek Çok Sık, `2`: Fen Bilimleri Sık, `3`: İleri Akademik)
   - `audio_url`, `is_custom`, `created_at`
2. **`word_progress` (FSRS Durumu)**:
   - `word_id` (PK), `state` (`new | learning | review | relearning | known`)
   - `stability`, `difficulty`, `elapsed_days`, `scheduled_days`, `reps`, `lapses`
   - `due_at`, `last_review_at`
3. **`sentence_entries` (Cümlelerim & Asenkron AI Kuyruğu)**:
   - `id`, `word_id`, `user_sentence`
   - `local_score` (0–100), `local_checks_json`
   - `ai_status` (`none | queued | processing | done | failed`)
   - `ai_feedback_json` *(gramer puanı, doğallık, düzeltilmiş cümle, akademik öneri)*
   - `is_read` (bildirim rozeti için), `created_at`, `reviewed_at`
4. **`curriculum_topics` (YÖKDİL Fen Müfredatı)**:
   - `id`, `category`, `title`, `description`, `subtopics_json`
   - `exam_weight` *(ÖSYM 80 soruluk ağırlık katsayısı)*
   - `mastery_score` (0–100, seviye testi ve çalışma ilerlemesiyle güncellenir)
   - `completed_units`, `total_units`, `last_studied_at`
5. **`daily_tasks` (Günlük Görevler — Default + Düzenlenebilir)**:
   - `id`, `task_date`, `topic_id` (nullable), `title`, `description`
   - `task_type` (`vocab_session | topic_study | grammar_drill | translation | reading | custom`)
   - `estimated_minutes`, `is_default_generated`, `is_completed`, `sort_order`, `user_notes`
6. **`diagnostic_runs`**:
   - `id`, `taken_at`, `vocab_scores_json`, `grammar_scores_json`, `estimated_yokdil_band`, `summary_json`
7. **`app_settings`**:
   - `exam_date` *(opsiyonel, boş bırakılabilir)*, `daily_study_minutes` (varsayılan `45`), `daily_new_words` (varsayılan `10`), `theme` (`light | dark`), `audio_accent` (`us | uk`), `gemini_api_key` *(opsiyonel)*, `ai_feedback_enabled` (`true | false`).

---

## 4. Çekirdek Algoritmalar ve YÖKDİL Analizi

### 4.1. FSRS-5 Aralıklı Tekrar Motoru (`src-tauri/src/fsrs.rs`)
- Her kelime kartında 4 derecelendirme: `1: Tekrar (Again)`, `2: Zor (Hard)`, `3: İyi (Good)`, `4: Kolay (Easy)`.
- Unutma eğrisi `Retrievability(t, S) = (1 + t / (9 * S))^-1` formülüyle modellenir; hedef hatırlama oranı `%90` olarak ayarlanır.
- Seviye belirleme testinde "biliniyor" olarak işaretlenen katman kelimeleri `known` veya yüksek başlangıç `stability` değeriyle başlatılır; böylece kullanıcı bildiği kelimelerle vakit kaybetmez.

### 4.2. Tutarlı Yerel Cümle Kontrol Motoru (`src-tauri/src/validator.rs`)
Kullanıcının yazdığı cümle **milisaniyeler içinde** yerel olarak aşağıdaki deterministik kontrollerden geçer:
1. **Morfolojik Kelime Kullanımı Kontrolü:** Hedef kelimenin sadece birebir hali değil, `inflections_json` listesindeki tüm çekim/zaman/çoğul formları ve ayrılabilir *phrasal verb* kalıpları (örn. `carry ... out`) kelime sınırlarıyla (`\b`) doğrulanır.
2. **Özgünlük Kontrolü:** Kullanıcının cümlesi, karttaki örnek cümlenin birebir kopyası mı? (Token benzerliği > %85 ise uyarı).
3. **Yapısal Tutarlılık Kontrolü:** Minimum anlamlı uzunluk (en az 5 kelime), büyük harfle başlama, noktalama ile bitiş, sadece hedef kelimeyi tekrarlayan anlamsız girişlerin elenmesi.
4. **Anlık Geri Bildirim:** Her kontrol için net yeşil/amber/kırmızı maddeler + karttaki **YÖKDİL Fen referans örnek cümlesi** ile yan yana kıyaslama görünümü.

### 4.3. Bekletmeyen Asenkron AI Geri Bildirim Kuyruğu (`src-tauri/src/ai_queue.rs`)
- Kullanıcı cümleyi gönderdiğinde:
  1. Yerel doğrulama anında tamamlanır ve SQLite’a kaydedilir.
  2. Eğer `ai_feedback_enabled == true` ve API anahtarı tanımlıysa kayıt `ai_status = 'queued'` olarak işaretlenir.
  3. **Kullanıcı beklemez** — kart anında sonraki adıma geçer.
  4. Arka plandaki `tokio` worker kuyruktaki cümleleri sırayla Gemini API’ye gönderir (JSON şemalı yanıt: gramer doğruluğu, akademik doğallık, varsa düzeltilmiş cümle ve kısa Türkçe açıklama).
  5. Yanıt geldiğinde SQLite güncellenir ve arayüze `ai-feedback-ready` olayı gönderilir; sol menüdeki **Cümlelerim** sekmesinde okunmamış rozet artar.

### 4.4. Yetkin Seviye Belirleme Testi (`src-tauri/src/diagnostic.rs`)
24 soruluk, yaklaşık 8–10 dakikalık çok boyutlu tanı testi:
- **Bölüm A — Kelime Katmanı Tarama (12 Soru):** Tier-1 (4), Tier-2 Fen Çekirdek (4), Tier-3 İleri Akademik & Phrasal Verbs (4). Bağlam içi İngilizce-İngilizce eşleştirme ve boşluk doldurma.
- **Bölüm B — YÖKDİL Fen Gramer & Okuma Mantığı (12 Soru):** Bağlaçlar (3), Edatlar (2), Zamanlar & Passive Voice (2), Cümlecik & Kısaltmalar (2), Cümle Tamamlama (2), Kısa Fen Paragraf Çıkarımı (1).
- **Kalibrasyon Çıktısı:**
  - Tahmini YÖKDİL başlangıç bandı (örn. `45–55`, `55–70`, `70+`).
  - Müfredattaki her konu başlığının `mastery_score` başlangıç değeri.
  - Günlük önerilen yeni kelime sayısı ve en yüksek öncelikli 3 odak konusu.

### 4.5. Dinamik Müfredat & Günlük Görev Planlayıcı (`src-tauri/src/planner.rs`)
ÖSYM’nin 80 soruluk YÖKDİL Fen dağılımı müfredata doğrudan ağırlık olarak işlenir:
- **Bağlaçlar & Geçiş İfadeleri** (Çok Yüksek Ağırlık — İlk 20, Cloze ve Cümle Tamamlama'nın temeli)
- **Okuma Parçaları (15/80)** & **Çeviri Teknikleri (12/80)**
- **Cümle Tamamlama (11/80)** & **Cloze Test (10/80)**
- **Edatlar & Prepositional Phrases** (Yüksek Ağırlık)
- **Zamanlar, Kipler & Edilgen Yapılar (Tenses/Modals/Passive)** (Fen metinlerinin temel omurgası)
- **Cümlecikler & Kısaltmalar (Relative/Noun Clauses, Gerund/Infinitive, Participles)**
- **Paragraf Tamamlama (6/80)** & **Anlam Bütünlüğünü Bozan Cümle (6/80)**
- **Kelime Bilgisi & Phrasal Verbs (6/80 doğrudan + tüm sınav)**

**Öncelik Formülü:**
$$\text{Öncelik Skoru} = \text{Sınav Ağırlığı} \times \left(1 - \frac{\text{Yetkinlik}}{100}\right) \times \text{Tekrar Gecikme Katsayısı}$$

- **Sınav Tarihi Belirsizse:** Günlük çalışma bütçesine göre (örn. 45 dk = 15 dk FSRS Kelime + 20 dk En Yüksek Öncelikli Müfredat Konusu + 10 dk Okuma/Çeviri pratiği) günlük görevler otomatik üretilir.
- **Sınav Tarihi Girilirse:** Kalan gün sayısına göre (son 14 gün deneme/tekrar tamponu bırakılarak) günlük konu ve kelime hızı otomatik ölçeklenir.
- **Tam Düzenlenebilirlik:** Üretilen tüm varsayılan görevler düzenlenebilir, süresi değiştirilebilir, yarına ertelenebilir, silinebilir veya kullanıcı kendi özel görevini ekleyebilir.

---

## 5. Önerilen Dosya Yapısı (Proposed Changes)

Proje `C:\Users\m0dY\.gemini\antigravity\scratch\yokdil-fen-studio` altında temiz, modüler bir yapıyla oluşturulacaktır:

### Backend (Rust / Tauri v2)
- #### [NEW] `src-tauri/Cargo.toml`
  Tauri v2, `rusqlite` (bundled), `serde`, `serde_json`, `tokio`, `reqwest` (audio & opsiyonel Gemini API), `chrono`, `regex`.
- #### [NEW] `src-tauri/src/db/mod.rs` & `schema.sql`
  SQLite bağlantı yönetimi, WAL modu, şema migrasyonları ve ilk açılış veri yükleyici.
- #### [NEW] `src-tauri/src/data/seed_words.json`
  200+ yüksek frekanslı YÖKDİL Fen Bilimleri kelimesi (Verbs, Nouns, Adjectives, Adverbs, Phrasal Verbs, Conjunctions) — İngilizce-İngilizce tanım, IPA, opsiyonel Türkçe anlam, Fen örnek cümlesi, eşdizimler ve tam çekim listeleriyle.
- #### [NEW] `src-tauri/src/data/seed_curriculum.json`
  YÖKDİL Fen Bilimleri resmi dağılım ağırlıklı tam müfredat ağacı ve alt konu listeleri.
- #### [NEW] `src-tauri/src/data/diagnostic_questions.json`
  24 soruluk kalibre edilmiş YÖKDİL Fen Seviye Belirleme Testi bankası.
- #### [NEW] `src-tauri/src/fsrs.rs`
  FSRS-5 hesaplama çekirdeği ve birim testleri.
- #### [NEW] `src-tauri/src/validator.rs`
  Deterministik yerel cümle doğrulama motoru ve birim testleri.
- #### [NEW] `src-tauri/src/planner.rs`
  Dinamik görev üreteci, tarih-opsiyonel tempo hesaplayıcı ve birim testleri.
- #### [NEW] `src-tauri/src/diagnostic.rs`
  Seviye belirleme puanlama ve başlangıç kalibrasyon motoru.
- #### [NEW] `src-tauri/src/audio.rs`
  Hibrit ses önbellek yöneticisi (Free Dictionary API -> yerel disk cache -> base64/asset akışı).
- #### [NEW] `src-tauri/src/ai_queue.rs`
  Arka plan `tokio` kuyruk işçisi ve Gemini API istemcisi (non-blocking).
- #### [NEW] `src-tauri/src/commands.rs` & `main.rs`
  Tauri IPC komutları (kelime oturumu, cümle kaydı, görev CRUD, müfredat güncelleme, CSV/JSON içe-dışa aktarım, ayarlar).

---

### Frontend (React + TypeScript + Tailwind CSS)
- #### [NEW] `src/styles/theme.css`
  Sıcak minimalist renk paleti (Açık: sıcak krem/kağıt tonları `#FAF8F5`, Koyu: göz yormayan kömür/arduvaz `#16171A`, yüksek okunabilirlikli tipografi).
- #### [NEW] `src/lib/tauri.ts` & `src/lib/tts.ts`
  Tiplenmiş IPC sarmalayıcıları ve Web Speech API çevrimdışı telaffuz yedeği.
- #### [NEW] `src/components/Layout.tsx`
  Sade sol gezinme çubuğu (5 sekme), canlı AI değerlendirme kuyruğu göstergesi ve tema geçişi.
- #### [NEW] `src/pages/DashboardPage.tsx`
  Bugünün özeti, günlük kelime hedefi butonu, düzenlenebilir günlük görev listesi, opsiyonel sınav sayacı / tempo ayarı.
- #### [NEW] `src/pages/VocabStudyPage.tsx`
  Odaklı kelime kartı akışı:
  - Varsayılan İngilizce–İngilizce tanım, IPA, tek tık / `R` telaffuz, eşdizimler
  - Gizli Türkçe ipucu (`T` veya tıkla aç)
  - Kart içi **Kendi Cümleni Kur** alanı -> anlık yerel kontrol + bekletmeyen arka plan AI kuyruğu
  - Klavye kısayolları (`Space`, `1–4`, `R`, `T`, `Enter`)
- #### [NEW] `src/pages/CurriculumPage.tsx`
  YÖKDİL Fen müfredat ağacı, soru ağırlık etiketleri, yetkinlik çubukları, alt konu işaretleyicileri ve görev yöneticisi.
- #### [NEW] `src/pages/LexiconPage.tsx`
  Tüm kelimeleri arama/filtreleme, yeni kelime ekleme, CSV/JSON içe-dışa aktarım ve **Cümlelerim** sekmesi (yerel kontrol + asenkron AI geri bildirim kartları).
- #### [NEW] `src/pages/DiagnosticSettingsPage.tsx`
  Seviye Belirleme Testi arayüzü, sonuç raporu ve uygulama ayarları (çalışma süresi, opsiyonel sınav tarihi, ses aksanı, opsiyonel Gemini API anahtarı).

---

## 6. Doğrulama Planı (Verification Plan)

### Otomatik Testler (Automated Tests)
1. **Rust Birim Testleri (`cargo test`):**
   - `fsrs.rs`: `Again/Hard/Good/Easy` geçişlerinin aralık ve `stability` değerlerini doğru hesapladığının testi.
   - `validator.rs`: Düzenli/düzensiz fiil çekimleri (`undergo` -> `underwent`), ayrılabilir *phrasal verb* (`carry the experiment out`), kopya cümle tespiti ve kısa/boş cümle reddi testleri.
   - `planner.rs`: Sınav tarihi varken ve yokken günlük görevlerin öncelik sırasına ve dakika bütçesine göre doğru üretildiğinin testi.
   - `diagnostic.rs`: Seviye testi yanıtlarına göre konu yetkinlik skorlarının ve önceliklerin doğru kalibre edildiğinin testi.
2. **Frontend Derleme & Tip Kontrolü:**
   - `npx tsc --noEmit && npm run build` — sıfır TypeScript/build hatası.
3. **Tauri Uygulama Derlemesi:**
   - `src-tauri` altında `cargo check` ve Tauri geliştirme/paketleme doğrulaması.

### Manuel Doğrulama (Manual Verification)
- Uygulamanın anlık açılması, Açık/Koyu tema geçişi ve klavye kısayollarının (`Space`, `1–4`, `R`, `T`) akıcı çalışması.
- Kelime kartında varsayılan İngilizce–İngilizce görünümün gelmesi, Türkçe karşılığın yalnızca istenince açılması.
- Telaffuz butonunun ilk tıklamada sesi önbelleklemesi, internet kapalıyken Windows TTS yedeğine düşmesi.
- Cümle yazıp gönderildiğinde yerel kontrolün anında çalışması, AI aktifken kullanıcıyı bekletmeden sonraki karta geçilmesi ve yanıtın arka planda **Cümlelerim** sekmesine düşmesi.
- Seviye belirleme testinin tamamlanması ve müfredat önceliklerinin/günlük görevlerin buna göre güncellenmesi; görevlerin düzenlenip kalıcı olarak kaydedilmesi.
- CSV/JSON dışa ve içe aktarımının sorunsuz çalışması.
