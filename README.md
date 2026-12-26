<p align="center"><img src="assets/logo/logo.svg" width="128" alt="atlas-disk logosu"></p>

# atlas-disk

[English](README.en.md)

Diskte yer kaplayanları görsel gösterir (küçük GrandPerspective). Bir klasörü paralel tarar, sonucu terminalde treemap ve sıralı liste olarak gösterir. Klasörlerin içine girip çıkarak yerin nereye gittiğini bulabilirsiniz.

Program taradığı hiçbir dosyayı silmez veya değiştirmez. Yalnızca siz isterseniz, adını sizin verdiğiniz yeni bir dosyaya tarama veya tablo yazar; var olan dosyanın üzerine yazmaz. Ağa bağlanmaz.

![atlas-disk penceresi, açık renkler: solda klasörün içindekiler, ortada iç içe kutulardan oluşan harita, altta seçili öğenin ayrıntıları](docs/ekran.png)

## Kurulum

**macOS**, [Homebrew](https://brew.sh) ile. Paket Apple Silicon ve Intel işlemcide çalışır:

```sh
brew install --cask 0furkancolak/tap/atlas-disk
```

**Linux** için paket Releases sayfasındadır.

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install atlas-disk
```

Kurulum dosyaları [son sürümün sayfasında](https://github.com/0furkancolak/atlas-disk/releases/latest): Mac için `.dmg`, Windows için `-setup.exe`, Debian ve Ubuntu için `.deb`. Windows dosyası imzasız olduğu için ilk açılışta uyarı çıkar.

**Hazır paket.** Paketler [Releases](https://github.com/0furkancolak/atlas-disk/releases) sayfasından elle de indirilebilir.

- macOS: `atlas-disk.app` dosyasını Uygulamalar klasörüne taşıyıp çift tıklayabilirsiniz. Program hangi klasörün taranacağını sorar. Paket Apple Silicon ve Intel işlemcide çalışır, imzalı ve Apple onaylıdır. Paketteki `atlas-disk` dosyası aynı programın komut satırı içindir.
- Windows (x86_64): `atlas-disk.exe` dosyasını `PATH` üzerindeki bir klasöre kopyalayabilirsiniz. Pencere `atlas-disk --gui` ile açılır. Paket imzasızdır, elle indirilirse Windows ilk açılışta uyarır.
- Linux: `atlas-disk` dosyasını `~/.local/bin` klasörüne, `share` klasörünün içindekileri `~/.local/share` klasörüne kopyalayabilirsiniz. Program böylece uygulama menüsünde de görünür. Çalışması için `libfontconfig1`, `libxkbcommon-x11-0` ve bir Vulkan sürücüsü (örneğin `mesa-vulkan-drivers`) gerekir.

**Kaynaktan.** Güncel kararlı Rust gerekir (1.101 ile denendi):

```sh
cargo install --path .                  # yalnızca terminal
cargo install --path . --features gui   # pencereyle birlikte
```

Pencere varsayılan derlemede yoktur, çünkü yüzlerce bağımlılık ekler. Linux'ta pencereyi derlemek için `libfontconfig-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev` paketleri de gerekir.

## Çalıştırma

```sh
atlas-disk ~/Projects         # treemap ekranını açar
atlas-disk --plain -n 5 ~     # en büyük 5 klasörü yazar
atlas-disk --json ~           # sonucu JSON olarak yazar

atlas-disk --show duplicates ~              # aynı içerikli dosyaları bulur
atlas-disk --show files --older-than 365 ~  # bir yıldır değişmeyen en büyük dosyalar
atlas-disk --save ocak.atlas ~              # taramayı kaydeder
atlas-disk --compare ocak.atlas ~           # o günden beri ne büyüdüğünü yazar
```

Kurmadan `cargo run --release -- ~/Projects` ile de deneyebilirsiniz.

Düz mod çıktısı:

```text
/home/kullanici/proje
112.9 MiB in 6 files and 5 folders

   60.0 MiB  53.1%  video
   34.0 MiB  30.1%  foto
   25.0 MiB  22.1%  foto/tatil
    4.0 MiB   3.5%  kod
```

Treemap ekranı (terminalde her kutu ayrı renktedir):

```text
/home/kullanici/proje
112.9 MiB in 5 entries
video/                      foto/                        60.0 MiB  53.2% video/
60.0 MiB                    34.0 MiB                     34.0 MiB  30.1% foto/
                                                         14.0 MiB  12.4% yedek.zip
                                                          4.0 MiB   3.5% kod/
                                                        900.0 KiB   0.8% notlar.txt




                            yedek.zip          kod/
                            14.0 MiB


                                               notla…
video/
q quit  up/down select  enter open  backspace back  r rescan  / search
```

Sığmayan adlar `…` ile kısaltılır, sığmayan boyutlar kutuya yazılmaz. Seçili girdinin tam adı en alttaki tuş satırının üstünde görünür.

### Tuşlar

| Tuş | İşlev |
| --- | --- |
| yukarı / aşağı, `k` / `j` | Listede gezinir |
| `PgUp` / `PgDn`, `Home` / `End` | Listede hızlı gezinir |
| `Enter`, sağ ok, `l` | Seçili klasörü açar |
| `Backspace`, sol ok, `h` | Üst klasöre döner |
| `/` | Bütün taramada ada göre arar; `Enter` eşleşmeyi klasöründe gösterir, `Esc` aramayı bitirir |
| `r` | Yeniden tarar, bulunduğunuz klasörde kalır |
| Fare | Tık seçer, seçiliye tık açar, tekerlek gezinir, sağ tık üst klasöre döner |
| `q`, `Esc`, `Ctrl-C` | Çıkar, tarama sürüyorsa iptal eder |

### Seçenekler

| Seçenek | İşlev |
| --- | --- |
| `--show KONU` | Klasörler yerine başka bir liste yazar: `folders`, `files` (en büyük dosyalar), `old` (bir yıldır değişmeyen en büyük dosyalar), `types` (türlere göre dağılım), `cleanup` (yeniden oluşturulabilen klasörler), `duplicates` (aynı içerikli dosyalar) |
| `--csv` | Her dosya ve klasörü tablo olarak yazar: yol, çeşit, tür, bayt, son değişiklik |
| `--min-size BOYUT` | Yalnızca en az bu boyuttaki dosyalar (`500K`, `10M`, `2G`) |
| `--older-than GÜN`, `--newer-than GÜN` | Yalnızca bu kadar gündür değişmeyen veya bu süre içinde değişen dosyalar |
| `--type TÜR` | Yalnızca `video`, `image`, `audio`, `document`, `archive`, `code`, `program` veya `other` dosyaları |
| `--save DOSYA` | Taramayı yeni bir dosyaya kaydeder |
| `--open DOSYA` | Taramak yerine kaydedilmiş taramayı gösterir |
| `--compare DOSYA` | Kaydedilmiş taramadan beri büyüyen ve küçülenleri yazar; `--gui` ile pencerede gösterir |
| `-p`, `--plain` | Treemap yerine en büyük klasörleri yazar. Çıktı terminal değilse kendiliğinden seçilir. |
| `-n N`, `--count N`, `--count=N` | Düz modda ve JSON çıktısında yazılacak satır sayısı (varsayılan 20). `--csv` bundan etkilenmez. |
| `--json` | Sonucu JSON olarak yazar |
| `--gui` | Pencereyi açar (`gui` özelliğiyle derlendiyse) |
| `--choose-folder` | Pencereyi açar, taranacak klasörü orada seçtirir |
| `--all-filesystems` | Klasörün altına bağlanmış başka dosya sistemlerini de tarar |

Süzgeç; treemap, pencere ve bütün çıktılar için geçerlidir. `--save` ise her zaman taramanın tamamını kaydeder.

Çıkış kodları: `0` başarılı, `1` verilen klasör veya dosya yok, okunamıyor ya da yazılamıyor, `2` hatalı argüman, `130` tarama treemap ekranında iptal edildi. Program sinyalle durdurulursa kabuk iki modda da 128 + sinyal numarasını gösterir: HUP 129, INT 130, QUIT 131, TERM 143. Windows'ta `Ctrl+Break` ile durdurulan program `0xC000013A` koduyla biter.

## Pencere

```sh
atlas-disk --gui ~/Projects   # klasörü tarayıp gösterir
atlas-disk --choose-folder    # klasörü pencerede seçtirir
```

Üstte araç çubuğu, solda liste, ortada çizim, altta seçili öğenin ayrıntıları durur. En alttaki satır taramanın toplamını, süren işi ve okunamayan klasörleri gösterir.

- **Harita ve halka:** Pencere haritayla açılır. Her kutu bir dosya veya klasördür, alanı diskte kapladığı yerle orantılıdır; klasörlerin içindekiler kendi çerçevelerinin içinde çizilir. Halka görünümünde her halka bir düzey daha derindir, ortada açık klasörün boyutu durur. Klasöre tıklayınca içine yakınlaşılır; halkanın ortasına tıklayınca üst klasöre dönülür. Dosyaya tıklayınca bulunduğu klasör açılır ve dosya seçilir.
- **Renkler:** Dosya türünü, son değişikliğin yaşını veya derinliği gösterir; anlamları çizimin altında yazar. Haritada yalnızca dosyalar ve içi çizilemeyecek kadar küçük klasörler renklidir. Klasörler en çok yer kaplayan türün ve en yeni değişikliğin rengini alır.
- **Listeler** (listenin üstündeki düğmeler veya `1`-`8`): klasörün içindekiler, en büyük dosyalar, büyük ve eski dosyalar, türlere göre dağılım, yeniden oluşturulabilenler, aynı içerikliler, karşılaştırma ve süzgeç. Bir satıra tıklayınca öğe çizimde gösterilir; bir türe tıklayınca yalnızca o türün dosyaları kalır. Araç çubuğunun başındaki düğme listeyi gizler ve gösterir.
- **Menü:** Sağ üstteki üç noktalı düğmede taramayı kaydetme, kaydedilmiş taramayı açma, karşılaştırma, CSV olarak yazma ve renk seçimi bulunur. macOS'ta aynı komutlar menü çubuğundaki File ve View menülerinde de vardır.
- **Arama:** Bütün taramada ada göre yapılır; büyük küçük harf ve aksan fark etmez ("sarki" yazınca "Şarkı" bulunur).
- Yeniden taramada bulunduğunuz klasör korunur. Tarama iptal edilirse önceki sonuç ekranda kalır.
- 760 noktadan dar pencerede liste çizimin yerini alır. Alçak pencerede ayrıntılar ve renklerin anlamı gizlenir.
- Renkler sistemin açık veya koyu temasını izler; menüden elle de seçilebilir.

![atlas-disk penceresi, koyu renkler: harita görünümü](docs/ekran-koyu.png)

| Tuş | İşlev |
| --- | --- |
| oklar, `h` `j` `k` `l`, `Enter`, `Backspace` | Terminaldeki gibi gezinir |
| `Cmd+F` veya `/` | Arar, `Esc` aramayı kapatır |
| `Cmd+R` veya `r` | Yeniden tarar, `Esc` taramayı iptal eder |
| `1`-`8` | Listeleri açar ve kapatır, `Esc` de kapatır |
| `v`, `c` | Görünümü (harita, halka) ve renklerin anlamını değiştirir |
| `Cmd+O` | Taranacak klasörü seçtirir |
| `Cmd+S`, `Cmd+Shift+O` | Taramayı kaydeder, kaydedilmiş taramayı açar |
| `Cmd+D` | Karşılaştırılacak kaydı seçtirir |
| `Cmd+E` | Gösterileni CSV olarak yazar |
| `Cmd+Shift+R` | Seçili girdiyi Finder'da, Windows'ta Explorer'da gösterir; Linux'ta klasörünü açar |
| `Cmd+T` | Renkleri değiştirir: sistem, açık, koyu |
| `Tab`, `Shift+Tab` | Düğmeler arasında gezinir, `Enter` basar |
| `Cmd+Q`, `Cmd+W` | Kapatır |

Linux ve Windows'ta `Cmd` yerine `Ctrl` kullanılır. Kısayollar düğmelerin ipuçlarında da yazar.

Simgeler [Lucide](https://lucide.dev) kümesindendir (ISC lisansı, `assets/icons/LICENSE`) ve programın içine gömülüdür. Linux'ta kuruluysa Inter, yoksa Noto Sans, Cantarell veya DejaVu Sans, Windows'ta Segoe UI yazı tipi kullanılır. Ekran görüntüleri macOS'ta alındı, içindeki klasör uydurmadır.

## JSON çıktısı

`--json`; `root`, `bytes`, `files`, `folders`, `skipped_mounts`, `largest_folders` (`path`, `bytes`) ve `unreadable` (`path`, `error`) alanlarını yazar. Boyutlar bayttır, `largest_folders` uzunluğu `-n` ile değişir. UTF-8 olmayan adlardaki geçersiz baytlar `�` ile değiştirilir.

## Nasıl çalışır

1. **Tarama** (`src/scan.rs`): İşlemci sayısına göre 4 ile 16 arası iş parçacığı ortak bir kuyruktan klasör alır, okur ve bulduğu alt klasörleri kuyruğa ekler.
2. **Boyut**: Dosyanın görünen boyutu değil, diskte ayrılan yer (`st_blocks × 512`) sayılır. Klasörlerin kendi kayıtları da toplama girer; sonuç `du -s` ile aynıdır. Windows'ta dosyanın ayrılan blokları, sıkıştırılmış ve seyrek (sparse) dosyalarda ise gerçekten saklanan bayt sayısı alınır; bir dosyanın ek veri akışları (alternate data stream) sayılmaz.
3. **Tekrarlar**: Sabit bağlantılı (hard link) dosya bir kez, yolu alfabetik olarak en küçük olan yerde sayılır; diğerleri `(hard link)` etiketiyle 0 bayt görünür. Aynı klasör iki yerde görünüyorsa (bind mount gibi) bir kez taranır.
4. **Sınırların dışı**: Sembolik bağlantılar izlenmez; yalnızca komutta verdiğiniz klasörün kendisi bağlantı olabilir. Başka dosya sistemleri atlanır ve sayısı bildirilir. Windows'ta birleşim noktaları (junction) da izlenmez; bir klasöre bağlanmış sürücü başka dosya sistemi sayılır.
5. **Hatalar**: Okunamayan alt klasörler taramayı durdurmaz; içlerine girildiğinde nedeni yazılır. Sayıları ekranda, ilk 10 tanesinin yolu ve nedeni program bitince görünür.
6. **Yerleşim** (`src/treemap.rs`, `src/sunburst.rs`): Squarified treemap algoritması alanı boyutlarla orantılı kutulara böler. Komşu kutular aynı kenar değerini paylaştığı için hücrelere yuvarlanınca üst üste binmez.
7. **Paylaşılan mantık**: Tarama, gezinme (`src/browser.rs`) ve yerleşim terminal ile pencerede aynıdır. Pencerenin durumu (`src/gui/model.rs`) çizimden ayrıdır ve penceresiz test edilir. Tarama, arama, süzgeç ve dosya okuma arka planda çalışır.
8. **Dosya türü** (`src/filetype.rs`): Yalnızca adın uzantısına bakılır, içerik okunmaz.
9. **Aynı içerikli dosyalar** (`src/duplicates.rs`): Yalnızca istenince çalışır. 1 MiB ve üstü dosyalardan boyutu aynı olanların önce ilk 16 KiB'ı, sonra tamamı okunup 128 bitlik özetleri karşılaştırılır.
10. **Kayıt** (`src/snapshot.rs`): Tarama, dosya içerikleri olmadan yol, boyut ve tarihleriyle ikili bir dosyaya yazılır. Açılırken her alan denetlenir; bozuk dosya hata verir.

`packaging/package.sh`, paketi `dist/` altında oluşturur.

Geliştirme kontrolleri: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`. Pencere için son ikisine `--features gui` eklenir.

## Sınırlar

- **macOS'ta denenenler** (macOS 27.3, Apple M4): Düz mod, `--json`, `--csv`, `--show`, `--save`, `--open`, `--compare` ve terminal ekranı. Toplamlar `/usr/share`, `/usr/lib` ve bir deneme klasöründe `du` ile aynı çıktı; APFS kopyası, sabit bağlantı, sembolik bağlantı, okunamayan klasör ve iki farklı Unicode biçimindeki Türkçe adlar denendi. Kullanıcı klasörlerine, disklere ve geçici klasöre yazmanın yasaklandığı bir ortamda `--json`, `--csv` ve aynı içerik araması yine tamamlandı; taranan dosyaların tarihleri ve boyutları değişmedi. Pencerede açık ve koyu renkler, dar pencere, menü çubuğu, `Cmd` kısayolları, klasör seçme ve kaydetme pencereleri denendi; pencere kapanınca program da bitti.
- **Windows'ta** testler GitHub'ın Windows Server 2022 makinesinde, NTFS üzerinde koşar: sabit bağlantı, junction, sıkıştırılmış ve seyrek dosya, uzun yol ve okunamayan klasör. Pencere orada ekran kartı olmadan açılıp ekran görüntüsüne bakıldı. Programı orada elle kullanan olmadı. Explorer'da gösterme, klasör ve dosya seçme pencereleri, ağ diskleri, ReFS, klasöre bağlanmış sürücüler ve OneDrive klasörleri denenmedi.
- Windows'ta terminalden açılan pencere, o terminal kapatılırsa kapanır.
- macOS'ta denenmeyenler: Gerçek bir Intel Mac (Intel sürümü Rosetta ile denendi), Finder'da gösterme, tam ekran, sistem teması değişirken pencerenin açık olması, korumalı ve iCloud klasörleri ve `/` taraması. Aşağıdaki maddelerden bunlarla ilgili olanlar sistemin bilinen davranışına dayanır.
- macOS'ta `~/Library` gibi korumalı klasörler, terminale "Tam Disk Erişimi" izni verilmediyse okunamayanlar arasında görünebilir.
- macOS'ta `/` taraması denenmedi. macOS 27.3'te `/`, `/Users` ve `/System/Volumes/Data` aynı aygıt numarasını taşıdığı için `/Users` atlanmaz ve iki yolda da görünse bir kez sayılması beklenir; hangi yolun altında görüneceği belli değildir. Doğrudan `~` taranabilir.
- iCloud'da duran, bu bilgisayara indirilmemiş klasörlerin listelenmesi, macOS'un bu listeleri indirmesine yol açabilir.
- APFS veya Btrfs kopyaları (clone) ortak blokları paylaşsa bile her kopya tam boyutuyla sayılır. Anlık görüntüler ve silinmiş ama açık duran dosyalar görünmez; toplam bu yüzden `df` ile aynı olmayabilir.
- Terminaldeki treemap yalnızca açık klasörün bir düzeyini çizer; iç içe görünüm, halka, renk kipleri ve yakınlaşma yalnızca pencerede vardır. Bir hücreye sığmayan küçük girdiler kutu olarak görünmez ama listede yer alır.
- Kutuların alanı karakter hücrelerine yuvarlandığı için oranlar yaklaşıktır; kesin değerler listededir.
- Bütün ağaç bellekte tutulur. Linux'ta yaklaşık 190 bin dosyalık bir taramada bellek kullanımı 53 MiB oldu; milyonlarca dosyada bu oranda artar.
- Sistemin yol uzunluğu sınırını (Linux'ta 4096, macOS'ta 1024 bayt) aşan klasörler okunamayan olarak sayılır.
- Pencere boyutunun değiştiği anda basılan bir tuş, kullanılan `crossterm` kütüphanesinin davranışı nedeniyle bir sonraki tuşa kadar işlenmeyebilir.
- Pencerenin eski görünümü Linux'ta sanal ekranda (Xvfb, yazılımla çizim) denendi. Bugünkü görünüm ve ekran sunucusuna ulaşılamadığında verilen hata iletisi Linux'ta henüz çalıştırılmadı; hata iletisinin testi CI'da çalışır. Wayland'de ve gerçek ekran kartıyla denenmedi. Elle seçilen renk kaydedilmez, pencere yeniden açılınca sistemin teması geçerlidir.
- Pencere açıkken ekran kartı sürücüsü kendi önbelleğini yazabilir (Linux'ta `~/.cache/mesa_shader_cache`). Program bunu denetlemez; terminal kullanımında hiçbir şey yazılmaz.
- Klasör ve dosya seçme pencereleri Linux'ta masaüstü portalı ister. Linux'taki deneme ortamında portal olmadığı için kaydetme, açma, karşılaştırma ve CSV sahte bir portalla denendi, gerçek seçme penceresi orada görülmedi. Dosya yöneticisini açma sahte bir `xdg-open` ile denendi.
- Arama kutusu basittir: imleç hep sondadır, metin seçilemez ve Çince gibi dillerin giriş yöntemleri desteklenmez. En büyük 1000 eşleşme listelenir.
- Pencerede haritada 24 pikselkareden, halkada tam turun yaklaşık binde birinden küçük kalan girdiler çizilmez, yerleri boş kalır. Halka en çok 5 düzey gösterir; daha derine tıklayarak inilebilir.
- Yakınlaşma yalnızca açık çizimde görünen klasörler arasında olur; uzak bir klasöre atlanınca görünüm doğrudan değişir.
- Yeniden oluşturulabilen klasörler adlarından tanınır (`node_modules`, `.cache`, yanında `Cargo.toml` olan `target` gibi). Bu yalnızca bir ipucudur, silmeden önce içine bakılmalıdır.
- Aynı içerik araması 1 MiB'tan küçük dosyalara bakmaz. APFS kopyaları gerçekte ortak blok paylaşıyorsa birini silmek yer açmayabilir. Buluttan indirilmemiş dosyaları okumak onların indirilmesine yol açabilir. Süzgeç veya tarama değişince sonuç silinir, arama yeniden başlatılmalıdır.
- Karşılaştırma yalnızca aynı klasörün taramaları arasında yapılır. Taşınan veya adı değişen dosya bir yerde silinmiş, öbüründe yeni görünür.
- Kaydedilmiş tarama yalnızca yazıldığı tür sistemde açılır: Windows'ta yazılan Windows'ta, macOS veya Linux'ta yazılan bu ikisinde.
- Kayıt dosyası şifresizdir ve bütün dosya adlarını içerir. Yaş, son değişiklik zamanından (mtime) hesaplanır ve tarihler UTC'dir.
- Terminalde program fareyi kullandığı için metin seçmek çoğu terminalde `Shift` (macOS Terminal'de `Fn`, iTerm2'de `Option`) basılı tutularak yapılır. Boyutlar 1024 tabanlıdır (KiB, MiB); Finder 1000 tabanlı gösterdiği için sayılar farklı görünür.
- Yanıt vermeyen bir ağ diskinde düz mod bekler; `Ctrl-C` ile durdurabilirsiniz.

## Lisans

[Apache-2.0](LICENSE). Kullanılan kütüphanelerin ve simgelerin lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. Güvenlik sorunları için [SECURITY.md](SECURITY.md), değişiklikler için [CHANGELOG.md](CHANGELOG.md) dosyasına bakabilirsiniz.
