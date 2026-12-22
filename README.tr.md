<div align="center">

<img src="assets/logo.svg" alt="office-web-icons logosu" width="140">

# office-web-icons

**Office kurmadan, Office dosyalarına gerçek Word, Excel ve PowerPoint simgelerini verin.**

[English](README.md) · [Türkçe](README.tr.md)

[![CI](https://img.shields.io/github/actions/workflow/status/burakboduroglu/office-web-icons/ci.yml?branch=main&label=ci&style=flat-square)](https://github.com/burakboduroglu/office-web-icons/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/burakboduroglu/office-web-icons?style=flat-square)](https://github.com/burakboduroglu/office-web-icons/releases/latest)
[![Lisans](https://img.shields.io/github/license/burakboduroglu/office-web-icons?style=flat-square)](LICENSE)
[![Son commit](https://img.shields.io/github/last-commit/burakboduroglu/office-web-icons?style=flat-square)](https://github.com/burakboduroglu/office-web-icons/commits/main)

![Rust](https://img.shields.io/badge/Rust-s%C4%B1f%C4%B1r_ba%C4%9F%C4%B1ml%C4%B1l%C4%B1k-000?style=flat-square&logo=rust)
![Windows](https://img.shields.io/badge/Windows-10_%7C_11_x64-000?style=flat-square&logo=windows)
![Boyut](https://img.shields.io/badge/exe-~290_KB-000?style=flat-square)

<img src="docs/word.png" width="72" alt="Word simgesi">
<img src="docs/excel.png" width="72" alt="Excel simgesi">
<img src="docs/powerpoint.png" width="72" alt="PowerPoint simgesi">

</div>

---

## Nedir?

Masaüstü Office yüklü değilse Windows `.docx`, `.xlsx` ve `.pptx` dosyalarının ne olduğunu bilemez. Bu dosyaları tarayıcı açar hale gelir ve Explorer'daki tüm Word, Excel ve PowerPoint belgeleri Chrome simgesiyle görünür.

`office-web-icons`, bunu düzelten ve tarayıcıyı açıcı olarak koruyan, bağımlılığı olmayan küçük bir Rust komut satırı aracıdır. Her şey kullanıcı profilinizde tutulur: yönetici izni yok, yükleyici yok, Office yok.

| Dosyalar | İşleyici | Simge |
| --- | --- | --- |
| `.docx`, `.doc` | Word (Web) | <img src="docs/word.png" width="20" alt=""> Word belgesi |
| `.xlsx`, `.xls` | Excel (Web) | <img src="docs/excel.png" width="20" alt=""> Excel çalışma kitabı |
| `.pptx`, `.ppt` | PowerPoint (Web) | <img src="docs/powerpoint.png" width="20" alt=""> PowerPoint sunusu |

## Öne çıkanlar

| Özellik | Nasıl çalışır? |
| --- | --- |
| **Gerçek simgeler** | Çok boyutlu (16–256 px) Word, Excel ve PowerPoint `.ico` dosyaları `%LOCALAPPDATA%\OfficeWebIcons` klasörüne yazılır. |
| **Kullanıcı bazında, yönetici yok** | Her şey `HKCU` ve profilinizde durur. Sistem genelinde değişiklik, servis ya da sürücü yoktur. |
| **Tarayıcı açıcı olarak kalır** | Üç küçük işleyici (Word (Web), Excel (Web), PowerPoint (Web)) dosyayı tarayıcınızla açar. |
| **Sağ tık Yeni menüsü** | Word Document, Excel Worksheet ve PowerPoint Presentation girdilerini ekler; gerçek, boş Office dosyaları oluşturur. Başka uygulamaların girdilerine dokunulmaz. |
| **Arka plan süreci yok** | Varsayılan olarak hiçbir şey arka planda çalışmaz. Deneysel ve isteğe bağlı bir yardımcı (`install --keep-order`) Yeni menüsünü Word, Excel, PowerPoint sırasında tutmayı dener. |
| **Korumalı anahtarlara dokunmaz** | Windows'un `UserChoice` varsayılan uygulama anahtarları değiştirilmez. Tek elle adım aşağıda anlatılıyor. |
| **Temiz kaldırma** | `uninstall` oluşturduğu her şeyi siler; CI bunu gerçek bir Windows runner'ında doğrular. |
| **Doğrulanabilir indirmeler** | Sürümler `SHA256SUMS.txt` ve GitHub build provenance attestation ile gelir. |

## Kurulum

[Son sürümden](../../releases/latest) `office-web-icons-windows-x64.zip` dosyasını indirin ve **kalıcı** bir klasöre çıkarın (örneğin `%LOCALAPPDATA%\Programs\office-web-icons`). Zip içinde `office-web-icons.exe`, yardımcı `office-web-icons-watch.exe`, iki README ve lisans bulunur. Ardından:

```powershell
.\office-web-icons.exe install
```

Varsayılan olarak arka planda hiçbir şey çalışmaz. `office-web-icons-watch.exe` yalnızca isteğe bağlı `--keep-order` kipinde kullanılır ([Sağ tık Yeni menüsü](#sağ-tık-yeni-menüsü)) ve ana exe'nin yanında durmalıdır. Dosyaları sonradan taşırsanız `install` komutunu yeni konumdan tekrar çalıştırın.

### Kullanım

```text
office-web-icons.exe install
office-web-icons.exe status
office-web-icons.exe uninstall
office-web-icons.exe install --browser "C:\Program Files\Mozilla Firefox\firefox.exe"
office-web-icons.exe install --keep-order     # deneysel, aşağıya bakın
```

`install` varsayılan tarayıcıyı otomatik bulur; Office dosyalarını farklı bir tarayıcıda açmak için `--browser <yol>` kullanın.

```text
office-web-icons 0.1.2
[ok] icon folder: C:\Users\you\AppData\Local\OfficeWebIcons (3/3 icons, 3/3 templates)
[ok] Word (Web) (WordWeb.Document)
      .docx ours (user choice)
      .doc  ours
[ok] Excel (Web) (ExcelWeb.Sheet)
      .xlsx ours
      .xls  ours
[ok] PowerPoint (Web) (PowerPointWeb.Slide)
      .pptx ours
      .ppt  ours
[ok] New menu entries: 3/3 (Word, Excel, PowerPoint)
[ok] New-menu order keeper: off (optional, enable with install --keep-order)
```

Simge hemen yenilenmediyse Dosya Gezgini'nde **F5**'e basın.

### İndirmeyi doğrulayın

Exe dosyaları kod imzalı değildir (sertifika ücretlidir, bu araç ücretsizdir), bu yüzden SmartScreen ilk çalıştırmada uyarabilir: **Ek bilgi, ardından Yine de çalıştır** seçin ya da kaynaktan derleyin. İndirdiğiniz dosyanın bu reponun CI çıktısı olduğunu doğrulamak için:

```powershell
# aynı sürümdeki SHA256SUMS.txt ile karşılaştırın
Get-FileHash .\office-web-icons.exe -Algorithm SHA256

# imzalı build provenance doğrulaması (GitHub CLI gerekir)
gh attestation verify .\office-web-icons.exe --repo burakboduroglu/office-web-icons
```

Bir antivirüs yanlış pozitif verirse lütfen [issue açın](../../issues/new/choose).

## Tek seferlik "Her zaman" adımı

Windows her dosya türü için mevcut varsayılan uygulamayı korur. Bir tür zaten başka bir uygulamaya kilitliyse (örneğin `.docx` Chrome ile açılıyorsa) araç bu anahtara **dokunmaz**; bunun yerine `install` bunu bildirir:

```text
[!] Windows protects the current default app for these file types,
    so it cannot be changed silently:
      .docx  currently opens with Applications\chrome.exe
    One-time step for each:
      right-click a file -> Open with -> Choose another app ->
      select the "(Web)" app -> Always
```

Kilitli her tür için bir kez yapın: `.docx` dosyasına sağ tıklayın, **Birlikte aç**, **Başka bir uygulama seç**, **Word (Web)**, ardından **Her zaman**. Ya da **Ayarlar, Uygulamalar, Varsayılan uygulamalar, Dosya türüne göre varsayılanları seç** yolunu kullanın. Windows'un bir programa otomatikleştirmeye izin vermediği tek adım budur.

## Sağ tık Yeni menüsü

| Yeni menü girdisi | Oluşturduğu dosya |
| --- | --- |
| Word Document (Web) | `Blank.docx` kopyası (geçerli, boş bir Word belgesi) |
| Excel Worksheet (Web) | `Blank.xlsx` kopyası (geçerli, boş bir Excel çalışma kitabı) |
| PowerPoint Presentation (Web) | `Blank.pptx` kopyası (geçerli, boş bir PowerPoint sunusu) |

Boş dosyalar `%LOCALAPPDATA%\OfficeWebIcons\Templates` klasöründe durur. Bir dosya türünde bu araç tarafından oluşturulmamış bir `ShellNew` girdisi zaten varsa (gerçek bir Office kurulumunun makine geneli girdisi dahil) ona dokunulmaz.

Varsayılan olarak girdilerin sırasına Windows karar verir ve uzantıya göre sıralar (Word, PowerPoint, Metin Belgesi, Excel). Deneysel ve isteğe bağlı `install --keep-order` kipi küçük bir yardımcı (`office-web-icons-watch.exe`, oturum açılışında `HKCU\...\Run\OfficeWebIconsOrder` ile başlar) çalıştırır; Explorer Yeni menü önbelleğini her yeniden kurduğunda değeri `.zzz`, `.docx`, `.xlsx`, `.pptx` olarak yeniden yazar. **Windows 11 build 26300'de bunun gözle görülür bir etkisi olmadı**: Explorer menü ilk açıldığında önbelleği alfabetik yeniden kurdu ve menüyü kendi bellek kopyasından çizmeyi sürdürdü. Bu yüzden varsayılan olarak kapalıdır; düz bir `install` onu tekrar kapatır ve girdilerini siler.

## Kaldırma

```powershell
.\office-web-icons.exe uninstall
```

Yardımcıyı durdurur, oturum açılış kaydını siler, Yeni menü önbelleğini temizler; simgeleri, şablonları, ProgID'leri, işleyicileri, yetenek kayıtlarını ve uzantı varsayılanlarını kaldırır. Ardından program klasörünü silebilirsiniz.

**Word (Web)** (veya Excel / PowerPoint) varsayılan yapıldıysa Windows korumalı bu seçimi kaldırılan işleyiciye işaret eder şekilde tutabilir. **Ayarlar, Uygulamalar, Varsayılan uygulamalar** bölümünden yeni bir varsayılan seçin ya da `install` komutunu tekrar çalıştırın; `uninstall` bu durumda sizi uyarır.

## Nasıl çalışır?

| Konum | Amaç |
| --- | --- |
| `%LOCALAPPDATA%\OfficeWebIcons\*.ico` | Word, Excel ve PowerPoint için çok boyutlu simgeler |
| `%LOCALAPPDATA%\OfficeWebIcons\Templates\` | Yeni menü için boş `.docx`, `.xlsx`, `.pptx` |
| `HKCU\Software\Classes\WordWeb.Document` (ve `ExcelWeb.Sheet`, `PowerPointWeb.Slide`) | `DefaultIcon`, tarayıcıyı çalıştıran `shell\open\command` ve `Application*` bilgileriyle ProgID'ler |
| `HKCU\Software\OfficeWeb\<Uygulama>\Capabilities` | Kayıtlı yetenekler ve `FileAssociations` |
| `HKCU\Software\RegisteredApplications` | Üç "(Web)" uygulamasını Windows'un varsayılan uygulama listelerinde gösterir |
| `HKCU\Software\Classes\.<uzantı>` + `OpenWithProgids` | Uzantıyı ilişkilendirir, işleyiciyi "Birlikte aç" listesinde gösterir |
| `HKCU\Software\Classes\.docx/.xlsx/.pptx\ShellNew` | Şablona işaret eden `FileName` ve `OfficeWebIcons=1` işaretçisi |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes` | Yalnızca `--keep-order` ile: Explorer'ın tek kullanımlık Yeni menü önbelleği; `.zzz`, `.docx`, `.xlsx`, `.pptx` ve sonra kalanlar sırasıyla yazılır |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` | Yalnızca `--keep-order` ile: sıra koruyucu yardımcıyı oturum açılışında başlatır |

`install` ve `uninstall`, Explorer'ın değişiklikleri alması için `SHChangeNotify(SHCNE_ASSOCCHANGED)` çağırır. Kaldırmada yalnızca bu aracın işaretçisini taşıyan üç `ShellNew` anahtarı silinir.

## Bilinmesi iyi olanlar

- **Platform:** Windows 10 / 11 x64.
- **Dosyaları açma:** Araç tarayıcınızı yalnızca dosya yoluyla başlatır. Windows 11'de Microsoft Edge ile (build 26300'de denendi) yerel bir `.docx` **gösterilmez, indirilir**, çünkü Edge'in yerleşik bir Office görüntüleyicisi yoktur. İçeriği tarayıcıda görmek için Office dosyalarını gösterebilen bir tarayıcı eklentisi ya da web uygulaması gerekir (örneğin Chrome için Google'ın Office Editing eklentisi).
- **Ne yapmaz:** Office kurmaz, belge göstermez veya düzenlemez, dosyanın açılış şeklini değiştirmez. Simgeleri, ilişkilendirmeleri ve Yeni menüsünü düzeltir.
- **Tarayıcılar:** Otomatik algılama varsayılan `http`/`https` işleyicinizi izler. Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Yandex, Waterfox ve LibreWolf tanınır; `--browser` herhangi bir exe'yi kabul eder.
- **Simgeler:** Word, Excel ve PowerPoint görselleri Microsoft'un Fabric marka simge setinden gelir ve Microsoft'un ticari markası olarak kalır. Bu proje resmi değildir ve Microsoft ile bağlantılı değildir.
- **Lisans:** Kod [MIT](LICENSE) altındadır. Microsoft simge görselleri bu lisansın kapsamında değildir.

## Kaynaktan derleme

Windows 10/11 ve kararlı bir Rust araç zinciri (1.88 veya üstü) gerekir. Üçüncü taraf crate yoktur.

```powershell
cargo build --release --locked
cargo test --release --locked
.\target\release\office-web-icons.exe install
```

`target\release` altında `office-web-icons.exe` ve yardımcı `office-web-icons-watch.exe` üretilir. CI her push ve pull request'te biçim denetimi, clippy, testler ve bir smoke test (gerçek kayıt defterine karşı iki kez install, status, uninstall) çalıştırır ve exe'leri artifact olarak yükler.

Rust ile, yalnızca `advapi32`, `kernel32` ve `shell32` Windows API'leri kullanılarak yazıldı. Simgeler Microsoft'un Fabric marka simge SVG'lerinden çok çözünürlüklü `.ico` dosyalarına dönüştürüldü; boş şablonlar `python-docx`, `openpyxl` ve `python-pptx` ile üretildi.

## Katkı

[Katkı rehberi](CONTRIBUTING.md) · [Davranış kuralları](CODE_OF_CONDUCT.md) · [Güvenlik politikası](SECURITY.md) · [Değişiklik günlüğü](CHANGELOG.md)

## Lisans

[MIT lisansı](LICENSE) altında yayınlanmıştır. Microsoft simge görselleri bu lisansın kapsamında değildir.

<div align="center">
<sub>Built by <a href="https://github.com/burakboduroglu">Burak Boduroğlu</a></sub>
</div>
