# YÖKDİL Fen Studio

YÖKDİL Fen Bilimleri sınavına hazırlananlar için geliştirilmiş, hızlı ve tamamen yerel çalışan masaüstü çalışma uygulaması (**Tauri v2 + Rust + React/TypeScript + SQLite**).

## Öne Çıkan Özellikler
- **Günlük YÖKDİL Fen Kelime Çalışması (FSRS-5):** Varsayılan İngilizce–İngilizce akademik tanımlar, eşdizimler ve Fen Bilimleri bağlam örnekleri. Türkçe karşılık varsayılan gizlidir (`T` tuşu veya tek tıkla açılır).
- **Hibrit Telaffuz + Disk Önbellek + IPA:** İlk oynatmada gerçek insan telaffuzu (US/UK MP3) yerel diske önbelleklenir; çevrimdışı durumlarda Windows yerleşik TTS anında devreye girer (`R` tuşu).
- **Tutarlı Yerel Cümle Kontrolü + Bekletmeyen Asenkron AI Kuyruğu:** Hedef kelimenin çekim/türev formlarını ve ayrılabilir *phrasal verb* yapılarını tanıyan anlık yerel kontrol; ayarlardan opsiyonel Gemini API anahtarı girilirse kullanıcıyı bekletmeden arka planda çalışan AI geri bildirim kuyruğu.
- **24 Soruluk Seviye Belirleme Testi:** Kelime katmanlarını ve YÖKDİL Fen gramer/okuma becerilerini ölçüp müfredat önceliklerini ve günlük görevleri otomatik kalibre eder.
- **YÖKDİL Fen Müfredat Listesi & Düzenlenebilir Günlük Görevler:** ÖSYM 80 soruluk sınav ağırlıklarına göre otomatik görev üretimi ve tam düzenlenebilir görev yöneticisi.
- **Kelime Bankası & İçe/Dışa Aktarım:** Hazır YÖKDİL Fen çekirdek veritabanı, özel kelime ekleme ve CSV/JSON içe-dışa aktarım.

## Geliştirme ve Çalıştırma
```bash
npm install
npm run tauri dev
```

## Derleme ve Test
```bash
npm run build
cd src-tauri && cargo test
```
