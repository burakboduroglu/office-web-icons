<p align="center">
  <img src="docs/word.png" width="88" alt="Word simgesi">
  <img src="docs/excel.png" width="88" alt="Excel simgesi">
  <img src="docs/powerpoint.png" width="88" alt="PowerPoint simgesi">
</p>

<h1 align="center">office-web-icons</h1>

<p align="center">
  <strong>Microsoft Office kurmadan, Office dosyalarına gerçek Word / Excel / PowerPoint simgelerini verin.</strong>
</p>

<p align="center">
  Türkçe · <a href="README.md">English</a>
</p>

<p align="center">
  <img alt="Rust, sıfır bağımlılık" src="https://img.shields.io/badge/Rust-s%C4%B1f%C4%B1r%20ba%C4%9F%C4%B1ml%C4%B1l%C4%B1k-000000?logo=rust">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%20%7C%2011-x64-0078D6?logo=windows">
  <img alt="Tek exe, ~420 KB" src="https://img.shields.io/badge/exe-~420%20KB-brightgreen">
  <img alt="MIT Lisansı" src="https://img.shields.io/badge/lisans-MIT-blue">
</p>

---

## Sorun

Bilgisayarda masaüstü Office yüklü değilse Windows `.docx`, `.xlsx` ve `.pptx` dosyalarının ne olduğunu bilemez. Bu dosyaları genellikle tarayıcı açar; bir süre sonra Explorer'daki tüm Word, Excel ve PowerPoint belgeleri Chrome simgesiyle görünmeye başlar.

Ofis dosyalarını tarayıcıda açmaya devam etmek isteyen hafif kurulumlar için bu can sıkıcı bir durumdur.

## Çözüm

`office-web-icons`, bağımlılığı olmayan küçük bir Rust komut satırı aracıdır. Tarayıcıyı açıcı olarak korurken Office dosyalarına doğru simgelerini verir:

- Resmi Word, Excel ve PowerPoint belge simgeleriyle boş şablonları `%LOCALAPPDATA%\OfficeWebIcons` klasörüne yazar
- Kullanıcı bazında üç web işleyicisi kaydeder: **Word (Web)**, **Excel (Web)** ve **PowerPoint (Web)** — bunlar dosyayı yalnızca tarayıcıyla açar
- `.docx` / `.doc`, `.xlsx` / `.xls` ve `.pptx` / `.ppt` uzantılarını bu işleyicilere bağlar
- Explorer'ın sağ tık **Yeni** menüsüne **Word Document (Web)**, **Excel Worksheet (Web)** ve **PowerPoint Presentation (Web)** girdilerini ekler; bunlar gerçek, boş Office dosyaları oluşturur. Bu araç tarafından eklenmemiş mevcut Yeni menü girdilerine dokunulmaz.
- Bu Yeni menü girdilerini **Word → Excel → PowerPoint** sırasında tutar. Bunun için küçük bir oturum açılış yardımcısı kullanılır (`office-web-icons-watch.exe`; yalnızca tek exe kullanıyorsanız ana exe'nin kendisi `watch` kipinde çalışır)
- Explorer'ı `SHChangeNotify` ile yeniler

Office kurulumu yok. Yönetici izni yok. Bağımlılık yok. Yükleyici yok. Her şey kullanıcı bazında tutulur; yalnızca küçük `.exe` dosyaları vardır.

| Dosyalar | İşleyici | Simge |
| --- | --- | --- |
| `.docx`, `.doc` | Word (Web) | <img src="docs/word.png" width="20" alt=""> Word belgesi |
| `.xlsx`, `.xls` | Excel (Web) | <img src="docs/excel.png" width="20" alt=""> Excel çalışma kitabı |
| `.pptx`, `.ppt` | PowerPoint (Web) | <img src="docs/powerpoint.png" width="20" alt=""> PowerPoint sunusu |

## Kullanım

```text
office-web-icons.exe install
office-web-icons.exe status
office-web-icons.exe uninstall
office-web-icons.exe install --browser "C:\Program Files\Mozilla Firefox\firefox.exe"
```

`install` varsayılan tarayıcıyı otomatik bulur. Office dosyalarının farklı bir tarayıcıda açılmasını isterseniz `--browser <yol>` kullanın.

Örnek `status` çıktısı:

```text
office-web-icons 0.1.0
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
[ok] New menu order: Word, Excel, PowerPoint
[ok] New-menu order keeper: running, starts at sign-in
```

> Simge hemen yenilenmediyse Dosya Gezgini'nde **F5**'e basın.

## Sağ tık → Yeni menüsü

`install`, Explorer'ın **Yeni** menüsüne üç girdi ekler:

| Yeni menü girdisi | Oluşturduğu dosya |
| --- | --- |
| Word Document (Web) | `Blank.docx` kopyası (geçerli, boş bir Word belgesi) |
| Excel Worksheet (Web) | `Blank.xlsx` kopyası (geçerli, boş bir Excel çalışma kitabı) |
| PowerPoint Presentation (Web) | `Blank.pptx` kopyası (geçerli, boş bir PowerPoint sunusu) |

Boş dosyalar `%LOCALAPPDATA%\OfficeWebIcons\Templates` klasöründe durur (`Blank.docx`, `Blank.xlsx`, `Blank.pptx`) ve `HKCU\Software\Classes\.docx|.xlsx|.pptx\ShellNew` altında `FileName` değeri ile `OfficeWebIcons=1` işaretçisi olarak kaydedilir. Bu dosya türlerinden birinde bu araç tarafından oluşturulmamış bir `ShellNew` girdisi zaten varsa o girdiye dokunulmaz.

Menü sonunda şu sırada görünür:

```text
Klasör
Kısayol
Bit eşlem resmi
Metin Belgesi
Word Document (Web)
Excel Worksheet (Web)
PowerPoint Presentation (Web)
Sıkıştırılmış (zipli) klasör
```

Windows, Yeni menüsünü tek kullanımlık bir önbellekte tutar (`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes`) ve bu önbelleği zaman zaman alfabetik olarak yeniden oluşturur — örneğin Explorer yeniden başladığında. Bu durumda uzantılar `.docx`, `.pptx`, `.xlsx` sırasına girer ve istenen sıra bozulur. Küçük bir yardımcı bu anahtarı izler; Explorer önbelleği her yeniden kurduğunda değeri `.zzz`, `.docx`, `.xlsx`, `.pptx` ve kalan girdiler sırasıyla yeniden yazar. Menüde görünmeyen `.zzz` çapası sayesinde Explorer'ın yerleşik **Metin Belgesi** girdisi Word'ün önünde kalır.

Yardımcı, sürüm zip'indeki `office-web-icons-watch.exe` dosyasıdır. Bu dosya ana exe'nin yanında yoksa `install` bunun yerine `office-web-icons.exe watch` komutunu kullanır; yani tek exe kendi başına da eksiksiz çalışır. Oturum açılışında başlamak için `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` altına kaydolur, kayıt defteri bildirimini bekleyerek boşta durur (sürekli yoklama yapmaz, yalnızca birkaç MB RAM kullanır) ve `uninstall` sinyal verdiğinde çıkar.

## Tek seferlik "Her zaman" adımı

Windows, her dosya türü için mevcut varsayılan uygulamayı korur (`UserChoice` / `UserChoiceLatest`). Bir dosya türü başka bir uygulamaya kilitliyse — örneğin `.docx` Chrome ile açılıyorsa — araç bu korumalı kayıt anahtarına **dokunmaz**.

Bunun yerine `install` şöyle bir uyarı verir:

```text
[!] Windows protects the current default app for these file types,
    so it cannot be changed silently:
      .docx  currently opens with Applications\chrome.exe
    One-time step for each:
      right-click a file -> Open with -> Choose another app ->
      select the "(Web)" app -> Always
```

Kilitli her dosya türü için bunu bir kez yapmanız yeterli:

1. Bir `.docx` dosyasına sağ tıklayın → **Birlikte aç** → **Başka bir uygulama seç**
2. **Word (Web)** seçeneğini seçin
3. **Her zaman** düğmesine basın

Alternatif olarak **Ayarlar → Uygulamalar → Varsayılan uygulamalar → Dosya türüne göre varsayılanları seç** yolundan `.docx` için **Word (Web)** seçebilirsiniz.

Bundan sonra dosya Word simgesiyle görünür ve yine tarayıcıda açılmaya devam eder. Windows'un tasarımı gereği otomatikleştirilemeyen tek adım budur.

## Kurulum

### Hazır exe'leri indir

[Releases](../../releases/latest) sayfasından `office-web-icons-windows-x64.zip` dosyasını indirin ve kalıcı bir klasöre çıkarın (örneğin `%LOCALAPPDATA%\Programs\office-web-icons`). Zip içinde `office-web-icons.exe`, yardımcı `office-web-icons-watch.exe`, `README.md`, `README.tr.md` ve `LICENSE` bulunur. Ardından çalıştırın:

```powershell
.\office-web-icons.exe install
```

Yalnızca `office-web-icons.exe` dosyasını indirdiyseniz (veya `office-web-icons-watch.exe` yanında değilse) bu da sorun değildir: `install`, ana exe'yi kendisi `watch` kipinde başlatır ve oturum açılışı için bu komutu kaydeder. Oturum açılışında bu komut, şablonların yanına yazılan küçük `watch-hidden.vbs` başlatıcısı üzerinden gizli başlatılır; konsol penceresi görünmez.

Oturum açılış yardımcısı, exe dosya(lar)ının bulunduğu klasörden çalışır; dosyaları sonradan taşırsanız `install` komutunu yeni konumdan tekrar çalıştırın.

Exe dosyaları kod imzalı değildir (sertifika ücretlidir, bu küçük ve ücretsiz bir araçtır), bu yüzden SmartScreen ilk çalıştırmada uyarabilir. **Ek bilgi → Yine de çalıştır** seçeneğini kullanın veya kaynaktan kendiniz derleyin. İndirdiğiniz dosyanın bu reponun CI çıktısı olduğunu doğrulamak için:

```powershell
# aynı release'teki SHA256SUMS.txt ile karşılaştırın
Get-FileHash .\office-web-icons.exe -Algorithm SHA256

# imzalı build provenance doğrulaması (GitHub CLI gerekir)
gh attestation verify .\office-web-icons.exe --repo burakboduroglu/office-web-icons
```

Bir antivirüs yanlış pozitif verirse lütfen issue açın.

### Kaynaktan derle

Kararlı bir Rust araç zinciri gerekir. Üçüncü taraf crate yoktur.

```powershell
cargo build --release
.\target\release\office-web-icons.exe install
```

`cargo build --release` hem `target\release\office-web-icons.exe` hem de yardımcı `target\release\office-web-icons-watch.exe` dosyasını üretir.

Testler:

```powershell
cargo test --release
```

## Kaldırma

```powershell
.\office-web-icons.exe uninstall
```

Bu komut yardımcıyı durdurur, oturum açılış kaydını siler, Word/Excel/PowerPoint girdilerini Yeni menü önbelleğinden temizler; simge dosyalarını, boş şablonları, üç ProgID'yi, web işleyicilerini, yetenek kayıtlarını ve uzantı varsayılanlarını kaldırır. Ardından program klasörünü silebilirsiniz.

Eğer **Word (Web)** (veya Excel/PowerPoint) seçeneğini varsayılan yaptıysanız Windows, korumalı bu seçimi kaldırılan işleyiciye işaret eder şekilde tutabilir. **Ayarlar → Uygulamalar → Varsayılan uygulamalar** bölümünden yeni bir varsayılan seçin ya da `install` komutunu tekrar çalıştırın. `uninstall` bu durumda sizi uyarır.

## Nasıl çalışır?

Her şey kullanıcı profilinizde tutulur; yönetici izni gerekmez:

| Konum | Amaç |
| --- | --- |
| `%LOCALAPPDATA%\OfficeWebIcons\*.ico` | Word, Excel ve PowerPoint için çok boyutlu simgeler (16–256 px) |
| `%LOCALAPPDATA%\OfficeWebIcons\Templates\Blank.docx/.xlsx/.pptx` | Yeni menü girdilerinin kullandığı boş Office dosyaları |
| `HKCU\Software\Classes\WordWeb.Document` (ve `ExcelWeb.Sheet`, `PowerPointWeb.Slide`) | `DefaultIcon`, tarayıcıyı çalıştıran `shell\open\command` ve `Application*` bilgileri |
| `HKCU\Software\OfficeWeb\<Uygulama>\Capabilities` | Kayıtlı yetenekler ve `FileAssociations` |
| `HKCU\Software\RegisteredApplications` | **Word (Web)**, **Excel (Web)** ve **PowerPoint (Web)** uygulamalarını Windows'un varsayılan uygulama listelerine ekler |
| `HKCU\Software\Classes\.<uzantı>` + `OpenWithProgids` | Uzantıları ilişkilendirir ve `(Web)` işleyicisini "Birlikte aç" listesinde gösterir |
| `HKCU\Software\Classes\.docx/.xlsx/.pptx\ShellNew` | Boş şablona işaret eden `FileName` değeri ve `OfficeWebIcons=1` işaretçisi |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes` | Explorer'ın tek kullanımlık Yeni menü önbelleği; `.zzz`, `.docx`, `.xlsx`, `.pptx` ve ardından mevcut girdiler sırasında tutulur |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` | Sıra koruyucu yardımcıyı oturum açılışında başlatır |

`install` ve `uninstall`, Explorer'ın değişiklikleri alması için `SHChangeNotify(SHCNE_ASSOCCHANGED)` çağırır. Korumalı `UserChoice` / `UserChoiceLatest` anahtarlarına asla dokunulmaz. Kaldırma sırasında yalnızca bu aracın oluşturduğu üç `ShellNew` anahtarı silinir; yardımcı yalnızca tek kullanımlık ShellNew önbellek değerini yeniden yazar.

## Bilinmesi iyi olanlar

- **Platform:** Windows 10 / 11 x64. Windows 11 üzerinde geliştirildi ve test edildi.
- **Ne yapmaz:** Office kurmaz, düzenleme özelliği eklemez, dosyanın açılış şeklini değiştirmez — dosyalar yine tarayıcıda açılır. Yalnızca simgeleri, ilişkilendirmeleri ve Yeni menüsünü düzeltir.
- **Tarayıcı desteği:** Otomatik algılama, varsayılan `http`/`https` işleyicinizi izler; Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Yandex, Waterfox ve LibreWolf tanınır. `--browser` ile herhangi bir tarayıcı exe'si zorlanabilir.
- **Simgeler:** Word, Excel ve PowerPoint görselleri Microsoft'un resmi Fabric marka simge setinden gelir ve Microsoft'un ticari markası olarak kalır. Bu proje resmi değildir ve Microsoft ile bağlantılı değildir.
- **Kod lisansı:** [MIT](LICENSE). Microsoft simge görselleri MIT lisansı kapsamında değildir.

## Emeği geçenler

- Rust ile, yalnızca Windows API'leri (`advapi32`, `kernel32`, `shell32`) kullanılarak yazıldı.
- Simgeler, Microsoft'un resmi Fabric marka simge SVG'lerinden çok çözünürlüklü `.ico` dosyalarına dönüştürüldü.
- Boş `.docx`, `.xlsx` ve `.pptx` şablonları `python-docx`, `openpyxl` ve `python-pptx` ile üretildi.
