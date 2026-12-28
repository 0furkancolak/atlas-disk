<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Atlas Disk logosu">

<h1>Atlas Disk</h1>

Diskinizde neyin yer kapladığını pencerede ya da terminalde harita olarak gösterir.

[Web sitesi](https://atlas-disk.nafru.com/) | [İndirme](https://github.com/0furkancolak/atlas-disk/releases/latest) | [Destek](https://github.com/sponsors/nafrucom)

[English](README.md) | Türkçe | [Deutsch](README.de.md)

[![Sürüm](https://img.shields.io/github/v/release/0furkancolak/atlas-disk)](https://github.com/0furkancolak/atlas-disk/releases/latest)
[![CI](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml)
[![Lisans: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Atlas Disk penceresi: solda boyuta göre klasörler, ortada iç içe kutulardan oluşan harita, altta seçili klasörün ayrıntıları. Klasör uydurmadır.">
</picture>

## Hangi sorunu çözer

Disk dolmak üzeredir ve klasörlere tek tek girip boyutlarına bakmak saatler alır. Yer çoğu zaman beklemediğiniz bir yerdedir: eski projelerin `node_modules` klasörleri, iki kez indirilmiş bir video, bir yıldır açılmamış bir sanal makine.

Atlas Disk klasörü tarar ve her şeyi boyutuyla orantılı çizer, büyük olan hemen göze çarpar. Sonra temizlikte yardımcı olur: neyin güvenle silinebileceğini, neye önce bakmak gerektiğini ve neyin kalması gerektiğini gösterir. Onayınız olmadan hiçbir şey silinmez. Siz bir yapay zekâ asistanı bağlamadıkça dosya adları ve boyutları bilgisayarınızda kalır.

## Özellikler

- **Harita ya da halka.** Klasörler iç içe kutular veya halkalar olarak görünür. Renkler dosya türünü, yaşı veya derinliği gösterir.
- **Gerçek boyut.** `du` gibi, diskte ayrılan yeri sayar. Sabit bağlantılı dosyalar bir kez sayılır.
- **Aynı içerikli dosyalar.** Önce boyutu, sonra içeriğin özetini karşılaştırır.
- **Uzun süredir dokunulmayan büyük dosyalar.** Bir yıldır değişmeyen en büyük dosyaların ayrı bir listesi vardır.
- **Temizleme.** Önbellekler, derleme klasörleri, eski kurulum dosyaları ve uygulamalar üç grupta listelenir: güvenle silinebilir, önce bakılmalı, silinmemeli. İşaretledikleriniz Çöp Sepeti'ne taşınır, isterseniz geri alabilirsiniz.
- **Harici diskler.** Bağlı diskler boş alanlarıyla listelenir, tıklayınca taranır. Temizleme onlarda da çalışır, içlerindeki yedekler korunur.
- **Claude ile çalışır.** Claude Desktop ve Claude Code, Atlas Disk'ten rapor alıp neyin temizlenebileceğini önerebilir. Bu bağlantı yalnızca okur.
- **Korunan veriler.** Sistem klasörleri, parolalar, e-postalar, fotoğraf arşivi ve proje geçmişi, seçilse bile pencereden silinemez.
- **Güncelleme.** Yeni sürüm çıkınca pencere haber verir, tıkladığınızda indirip kurar. Linux'ta indirme sayfasını açar. GitHub'a günde bir bakar, bunu menüden kapatabilirsiniz.
- **Eski taramayla karşılaştırma.** Taramayı saklayabilir, o günden beri neyin büyüdüğünü sonra görebilirsiniz.
- **Süzgeç ve arama.** Sonuç boyuta, yaşa ve türe göre daraltılabilir, ada göre aranabilir.
- **Terminal ve betikler.** Harita terminalde de çalışır, örneğin pencere açılamayan bir sunucuda. Çıktı metin, JSON veya CSV olabilir.

## Kurulum

**macOS** (13 veya üstü, Apple Silicon ve Intel) için [Homebrew](https://brew.sh) kullanılabilir. Terminal komutu da uygulamayla birlikte kurulur:

```sh
brew install --cask 0furkancolak/tap/atlas-disk
```

**Windows** (x86_64) için [Scoop](https://scoop.sh) kullanılabilir:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install atlas-disk
```

**Kurulum dosyaları** [son sürümün sayfasındadır](https://github.com/0furkancolak/atlas-disk/releases/latest): macOS için `.dmg`, Windows için `setup.exe`, Debian ve Ubuntu için `.deb` (x86_64). Diğer Linux dağıtımları için `.tar.gz` ve `SHA256SUMS` da aynı sayfadadır. Mac paketi imzalıdır ve Apple onaylıdır. Windows dosyaları imzasızdır, bu yüzden elle indirdiğiniz kopyayı açarken Windows uyarı gösterir.

**Kaynaktan** kurmak için güncel kararlı Rust gerekir:

```sh
git clone https://github.com/0furkancolak/atlas-disk
cd atlas-disk
cargo install --path . --locked                  # yalnızca terminal
cargo install --path . --locked --features gui   # pencereyle birlikte
```

Linux'ta pencereyi derlemek için `libfontconfig-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev` paketleri gerekir.

## Hızlı başlangıç

```sh
atlas-disk ~/Projects                       # terminalde harita
atlas-disk --gui ~/Projects                 # aynı klasör pencerede
atlas-disk --show duplicates ~              # aynı içerikli dosyalar
atlas-disk --show files --older-than 365 ~  # bir yıldır değişmeyen en büyük dosyalar
atlas-disk --save ocak.atlas ~              # taramayı saklar
atlas-disk --compare ocak.atlas ~           # o taramadan beri büyüyenler
```

Uygulama açılınca disklerinizi gösterir, dilerseniz bir klasör de seçebilirsiniz. Tarama bitince en alttaki satırda ne kadar yerin güvenle silinebileceği yazar. Haritada bir klasöre tıklayınca içine yakınlaşılır. Listenin üstündeki düğmelerle en büyük dosyalara, eski dosyalara, aynı içeriklilere ve diğer listelere geçebilirsiniz. En çok işe yarayan tuşlar:

| Tuş | İşlevi |
| --- | --- |
| Ok tuşları, `Enter`, `Backspace` | Seçer, klasörü açar, üst klasöre döner |
| `Cmd+O`, `Cmd+R` | Klasör seçtirir, yeniden tarar |
| `Cmd+F` | Ada göre arar |
| `1` ile `8` arası | Listelerden birini açar |
| `V`, `C` | Harita ile halka arasında geçer, renklerin anlamını değiştirir |
| `Boşluk`, `Cmd+Backspace` | Temizleme listesinde işaretler, Çöp Sepeti'ne taşır |
| `Cmd+S`, `Cmd+D` | Taramayı saklar, saklanan bir taramayla karşılaştırır |

Linux ve Windows'ta `Cmd` yerine `Ctrl` kullanılır. Terminalde `/` arar, `q` çıkar.

## Claude bağlantısı

Claude Code için tek komut yeterlidir:

```sh
claude mcp add --scope user atlas-disk -- atlas-disk --mcp
```

Claude Desktop'ta Settings, Developer, Edit Config yolundan açılan dosyaya şunu ekleyip Claude'u yeniden başlatabilirsiniz. Windows ve Linux'ta `command` değeri, `where atlas-disk` ya da `which atlas-disk` komutunun yazdığı yoldur:

```json
{
  "mcpServers": {
    "atlas-disk": {
      "command": "/Applications/Atlas Disk.app/Contents/MacOS/atlas-disk",
      "args": ["--mcp"]
    }
  }
}
```

Ardından örneğin "Harici diskimde neyi temizleyebilirim?" diye sorabilirsiniz. Claude dosyaların adını, boyutunu ve tarihini görür, içeriğini görmez. Bu bağlantıyla hiçbir şey silemez, öğeleri pencerede kendiniz Çöp Sepeti'ne taşırsınız. Aynı bağlantı, Model Context Protocol (MCP) destekleyen diğer asistanlarla da çalışır.

## Sınırlar

- Temizleme grupları ada ve yere bakan bir ipucudur. Yer, Çöp Sepeti boşaltılınca açılır. Terminalde liste görünür ama silme yapılamaz.
- Saklanan tarama bütün dosya adlarını içerir ve şifreli değildir.
- Ortak blok paylaşan kopyalar (APFS, Btrfs) tam boyutla sayılır, birini silmek yer açmayabilir. Aynı içerik araması 1 MiB'tan küçük dosyalara bakmaz.
- Bütün ağaç bellekte tutulur.

[Listenin tamamı](docs/usage.tr.md#sınırlar) ayrıntılı başvurudadır.

## Belgeler

- [Ayrıntılı başvuru](docs/usage.tr.md): bütün seçenekler ve tuşlar, nasıl çalıştığı, sınırların tamamı
- [Değişiklikler](CHANGELOG.md)
- `atlas-disk --help` seçenekleri terminalde gösterir (İngilizce)

## Katkı

Hataları ve önerilerinizi [issue](https://github.com/0furkancolak/atlas-disk/issues) olarak yazabilirsiniz. Pull request göndermeden önce testler `cargo test --locked` ile çalıştırılabilir. Pencerenin testleri için komuta `--features gui` eklenir. Güvenlik sorunları herkese açık yazılmadan, [SECURITY.md](SECURITY.md) dosyasında anlatıldığı gibi özel olarak bildirilebilir. Diğer konular için [Nafru iletişim sayfası](https://nafru.com/tr/iletisim) kullanılabilir.

## Destek

Atlas Disk size zaman kazandırıyorsa geliştirilmesine [GitHub Sponsors](https://github.com/sponsors/nafrucom) üzerinden destek olabilirsiniz. Destek olsanız da olmasanız da bütün özellikler ücretsiz kalır.

## Lisans

[Apache-2.0](LICENSE). Üçüncü taraf yazılımların lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. [Nafru](https://nafru.com/tr) tarafından geliştirilir.
