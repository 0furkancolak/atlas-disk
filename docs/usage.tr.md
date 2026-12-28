# Atlas Disk: ayrıntılı başvuru

[README sayfasına dönüş](../README.tr.md) | [English](usage.md) | Türkçe

## Paketten elle kurulum

[Releases](https://github.com/0furkancolak/atlas-disk/releases) sayfasında macOS için `.dmg`, Windows için `-setup.exe`, Linux için `.deb` ve `.tar.gz` bulunur.

- macOS: `.dmg` dosyasını açıp `Atlas Disk.app` uygulamasını Uygulamalar klasörüne sürükleyebilir, sonra çift tıklayabilirsiniz. Program hangi klasörün taranacağını sorar. Paket Apple Silicon ve Intel işlemcide çalışır, imzalı ve Apple onaylıdır. `brew install --cask 0furkancolak/tap/atlas-disk` aynı uygulamayı kurar ve `atlas-disk` komutunu da `PATH` üzerine ekler.
- Windows (x86_64): Program `-setup.exe` veya Scoop ile kurulabilir. Pencere `atlas-disk --gui` ile açılır. Paket imzasızdır, elle indirilirse Windows ilk açılışta uyarır.
- Linux: `.deb` paketini kurabilir ya da `.tar.gz` arşivini açıp `atlas-disk` dosyasını `~/.local/bin` klasörüne, `share` klasörünün içindekileri `~/.local/share` klasörüne kopyalayabilirsiniz. Program böylece uygulama menüsünde de görünür. Çalışması için `libfontconfig1`, `libxkbcommon-x11-0` ve bir Vulkan sürücüsü (örneğin `mesa-vulkan-drivers`) gerekir.

Kaynaktan derlemede pencere varsayılan olarak yoktur, çünkü yüzlerce bağımlılık ekler. `--features gui` ile eklenir.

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
| `/` | Bütün taramada ada göre arar. `Enter` eşleşmeyi klasöründe gösterir, `Esc` aramayı bitirir |
| `r` | Yeniden tarar, bulunduğunuz klasörde kalır |
| Fare | Tık seçer, seçiliye tık açar, tekerlek gezinir, sağ tık üst klasöre döner |
| `q`, `Esc`, `Ctrl-C` | Çıkar, tarama sürüyorsa iptal eder |

### Seçenekler

| Seçenek | İşlev |
| --- | --- |
| `--show KONU` | Klasörler yerine başka bir liste yazar: `folders`, `files` (en büyük dosyalar), `old` (bir yıldır değişmeyen en büyük dosyalar), `types` (türlere göre dağılım), `cleanup` (güvenle silinebilenler, önce bakılması gerekenler ve kalması gerekenler), `duplicates` (aynı içerikli dosyalar) |
| `--csv` | Her dosya ve klasörü tablo olarak yazar: yol, çeşit, tür, bayt, son değişiklik |
| `--min-size BOYUT` | Yalnızca en az bu boyuttaki dosyalar (`500K`, `10M`, `2G`) |
| `--older-than GÜN`, `--newer-than GÜN` | Yalnızca bu kadar gündür değişmeyen veya bu süre içinde değişen dosyalar. İkisinden yalnızca biri kullanılabilir |
| `--type TÜR` | Yalnızca `video`, `image`, `audio`, `document`, `archive`, `code`, `program` veya `other` dosyaları |
| `--save DOSYA` | Taramayı yeni bir dosyaya kaydeder |
| `--open DOSYA` | Taramak yerine kaydedilmiş taramayı gösterir |
| `--compare DOSYA` | Kaydedilmiş taramadan beri büyüyen ve küçülenleri yazar. `--gui` ile pencerede gösterir |
| `-p`, `--plain` | Treemap yerine en büyük klasörleri yazar. Çıktı terminal değilse kendiliğinden seçilir. |
| `-n N`, `--count N`, `--count=N` | Düz modda ve JSON çıktısında yazılacak satır sayısı (1 ile 100000 arası, varsayılan 20). `--csv` bundan etkilenmez. |
| `--json` | Sonucu JSON olarak yazar |
| `--gui` | Pencereyi açar (`gui` özelliğiyle derlendiyse) |
| `--choose-folder` | Pencereyi açar, taranacak klasörü orada seçtirir |
| `--all-filesystems` | Klasörün altına bağlanmış başka dosya sistemlerini de tarar |
| `--mcp` | Bir yapay zekâ asistanına Model Context Protocol ile yanıt verir, bkz. [Claude bağlantısı](../README.tr.md#claude-bağlantısı) |

Süzgeç: Treemap, pencere ve bütün çıktılar için geçerlidir. `--save` ise her zaman taramanın tamamını kaydeder.

Çıkış kodları: `0` başarılı, `1` verilen klasör veya dosya yok, okunamıyor ya da yazılamıyor, `2` hatalı argüman, `130` tarama treemap ekranında iptal edildi. Program sinyalle durdurulursa kabuk iki modda da 128 + sinyal numarasını gösterir: HUP 129, INT 130, QUIT 131, TERM 143. Windows'ta `Ctrl+Break` ile durdurulan program `0xC000013A` koduyla biter.

## Pencere

```sh
atlas-disk --gui ~/Projects   # klasörü tarayıp gösterir
atlas-disk --choose-folder    # klasörü pencerede seçtirir
```

Üstte araç çubuğu, solda liste, ortada çizim, altta seçili öğenin ayrıntıları durur. En alttaki satır taramanın toplamını, süren işi ve okunamayan klasörleri gösterir.

- **Harita ve halka:** Pencere haritayla açılır. Her kutu bir dosya veya klasördür, alanı diskte kapladığı yerle orantılıdır. Klasörlerin içindekiler kendi çerçevelerinin içinde çizilir. Halka görünümünde her halka bir düzey daha derindir, ortada açık klasörün boyutu durur. Klasöre tıklayınca içine yakınlaşılır. Halkanın ortasına tıklayınca üst klasöre dönülür. Dosyaya tıklayınca bulunduğu klasör açılır ve dosya seçilir.
- **Renkler:** Dosya türünü, son değişikliğin yaşını veya derinliği gösterir. Anlamları çizimin altında yazar. Haritada yalnızca dosyalar ve içi çizilemeyecek kadar küçük klasörler renklidir. Klasörler en çok yer kaplayan türün ve en yeni değişikliğin rengini alır.
- **Listeler** (listenin üstündeki düğmeler veya `1`-`8`): klasörün içindekiler, en büyük dosyalar, büyük ve eski dosyalar, türlere göre dağılım, temizleme, aynı içerikliler, karşılaştırma ve süzgeç. Bir satıra tıklayınca öğe çizimde gösterilir. Bir türe tıklayınca yalnızca o türün dosyaları kalır. Araç çubuğunun başındaki düğme listeyi gizler ve gösterir.
- **Temizleme:** Listede üç grup vardır. *Safe to delete* grubunda programların yeniden oluşturduğu önbellekler ve derleme klasörleri durur. *Look first* grubunda uygulamalar, İndirilenler'deki kurulum dosyaları, sanal makineler gibi yalnızca sizin karar verebileceğiniz öğeler bulunur. *Do not delete here* grubu, kalması gereken büyük öğeleri nedeniyle birlikte gösterir. Öğeler tıklayarak veya boşluk tuşuyla işaretlenir, ilk grubun tamamı tek düğmeyle işaretlenebilir. Taşımadan önce bir pencere öğeleri ve boyutlarını gösterip onay ister. Ardından klasör yeniden taranır. Çizimin altındaki çöp düğmesi aynı işi seçili herhangi bir öğe için yapar.
- **Diskler:** İlk ekran ve menü, harici olanlarla birlikte bağlı diskleri boş alanlarıyla gösterir. Tıklayınca disk taranır. Yeni takılan disk yaklaşık iki saniye içinde listeye gelir. Ağ diskleri, optik sürücüler ve salt okunur disk görüntüleri listede yoktur, **Choose folder** ile yine açılabilirler.
- **Güncelleme:** Pencere açılışta ve sonra günde bir kez GitHub'dan en yeni sürümü sorar. Yeni sürüm varsa altta bir çubuk çıkar. **Download** indirir, **Install and restart** kurup uygulamayı yeniden açar, siz tıklamadan çalışan iş kesilmez. Kurmadan önce macOS'ta geliştirici imzası, Windows'ta sürümün sağlama toplamı denetlenir. Arşivden ya da Scoop ile kurulan kopyalarda ve Linux paketlerinde bunun yerine indirme sayfası açılır. Menüdeki **Turn automatic update checks on or off** günlük bakışı kapatıp açar, **Check for updates** hemen bakar. GitHub'a giden soruda sizinle ya da dosyalarınızla ilgili bilgi yoktur. Terminal güncelleme aramaz.
- **Menü:** Sağ üstteki üç noktalı düğmede taramayı kaydetme, kaydedilmiş taramayı açma, karşılaştırma, CSV olarak yazma ve renk seçimi bulunur. macOS'ta aynı komutlar menü çubuğundaki File ve View menülerinde de vardır.
- **Arama:** Bütün taramada ada göre yapılır. Büyük küçük harf ve aksan fark etmez ("sarki" yazınca "Şarkı" bulunur).
- Yeniden taramada bulunduğunuz klasör korunur. Tarama iptal edilirse önceki sonuç ekranda kalır.
- 760 noktadan dar pencerede liste çizimin yerini alır. Alçak pencerede ayrıntılar ve renklerin anlamı gizlenir.
- Renkler sistemin açık veya koyu temasını izler. Menüden elle de seçilebilir.

![Atlas Disk penceresi, koyu renkler: harita görünümü](ekran-koyu.png)

| Tuş | İşlev |
| --- | --- |
| oklar, `h` `j` `k` `l`, `Enter`, `Backspace` | Terminaldeki gibi gezinir |
| `Cmd+Aşağı`, `Cmd+Yukarı` | Seçili klasörü açar, üst klasöre döner |
| `Cmd+F` veya `/` | Arar, `Esc` aramayı kapatır |
| `Cmd+R` veya `r` | Yeniden tarar, `Esc` taramayı iptal eder |
| `1`-`8` | Listeleri açar ve kapatır, `Esc` de kapatır |
| `v`, `c` | Görünümü (harita, halka) ve renklerin anlamını değiştirir |
| `Cmd+O` | Taranacak klasörü seçtirir |
| `Cmd+S`, `Cmd+Shift+O` | Taramayı kaydeder, kaydedilmiş taramayı açar |
| `Cmd+D` | Karşılaştırılacak kaydı seçtirir |
| `Cmd+E` | Gösterileni CSV olarak yazar |
| `Cmd+Shift+R` | Seçili girdiyi Finder'da, Windows'ta Explorer'da gösterir. Linux'ta klasörünü açar |
| `Boşluk` | Temizleme listesinde seçili öğeyi işaretler |
| `Cmd+Backspace` | Onay ister, sonra işaretlenenleri veya seçili öğeyi Çöp Sepeti'ne taşır |
| `Cmd+T` | Renkleri değiştirir: sistem, açık, koyu |
| `Tab`, `Shift+Tab` | Düğmeler arasında gezinir, `Enter` basar |
| `Cmd+Q`, `Cmd+W` | Kapatır |

Linux ve Windows'ta `Cmd` yerine `Ctrl` kullanılır. Kısayollar düğmelerin ipuçlarında da yazar.

Simgeler [Lucide](https://lucide.dev) kümesindendir (ISC lisansı, `assets/icons/LICENSE`) ve programın içine gömülüdür. Linux'ta kuruluysa Inter, yoksa Noto Sans, Cantarell veya DejaVu Sans, Windows'ta Segoe UI yazı tipi kullanılır. Ekran görüntüleri macOS'ta alındı, içindeki klasör uydurmadır.

## JSON çıktısı

`--json`: `root`, `bytes`, `files`, `folders`, `skipped_mounts`, `largest_folders` (`path`, `bytes`) ve `unreadable` (`path`, `error`) alanlarını yazar. Boyutlar bayttır, `largest_folders` uzunluğu `-n` ile değişir. UTF-8 olmayan adlardaki geçersiz baytlar `�` ile değiştirilir.

## Nasıl çalışır

1. **Tarama** (`src/scan.rs`): İşlemci sayısına göre 4 ile 16 arası iş parçacığı ortak bir kuyruktan klasör alır, okur ve bulduğu alt klasörleri kuyruğa ekler.
2. **Boyut**: Dosyanın görünen boyutu değil, diskte ayrılan yer (`st_blocks × 512`) sayılır. Klasörlerin kendi kayıtları da toplama girer. Sonuç `du -s` ile aynıdır. Windows'ta dosyanın ayrılan blokları, sıkıştırılmış ve seyrek (sparse) dosyalarda ise gerçekten saklanan bayt sayısı alınır. Bir dosyanın ek veri akışları (alternate data stream) sayılmaz.
3. **Tekrarlar**: Sabit bağlantılı (hard link) dosya bir kez, yolu alfabetik olarak en küçük olan yerde sayılır. Diğerleri `(hard link)` etiketiyle 0 bayt görünür. Aynı klasör iki yerde görünüyorsa (bind mount gibi) bir kez taranır.
4. **Sınırların dışı**: Sembolik bağlantılar izlenmez. Yalnızca komutta verdiğiniz klasörün kendisi bağlantı olabilir. Başka dosya sistemleri atlanır ve sayısı bildirilir. Windows'ta birleşim noktaları (junction) da izlenmez. Bir klasöre bağlanmış sürücü başka dosya sistemi sayılır.
5. **Hatalar**: Okunamayan alt klasörler taramayı durdurmaz. İçlerine girildiğinde nedeni yazılır. Sayıları ekranda, ilk 10 tanesinin yolu ve nedeni program bitince görünür.
6. **Yerleşim** (`src/treemap.rs`, `src/sunburst.rs`): Squarified treemap algoritması alanı boyutlarla orantılı kutulara böler. Komşu kutular aynı kenar değerini paylaştığı için hücrelere yuvarlanınca üst üste binmez.
7. **Paylaşılan mantık**: Tarama, gezinme (`src/browser.rs`) ve yerleşim terminal ile pencerede aynıdır. Pencerenin durumu (`src/gui/model.rs`) çizimden ayrıdır ve penceresiz test edilir. Tarama, arama, süzgeç ve dosya okuma arka planda çalışır.
8. **Dosya türü** (`src/filetype.rs`): Yalnızca adın uzantısına bakılır, içerik okunmaz.
9. **Aynı içerikli dosyalar** (`src/duplicates.rs`): Yalnızca istenince çalışır. 1 MiB ve üstü dosyalardan boyutu aynı olanların önce ilk 16 KiB'ı, sonra tamamı okunup 128 bitlik özetleri karşılaştırılır.
10. **Kayıt** (`src/snapshot.rs`): Tarama, dosya içerikleri olmadan yol, boyut ve tarihleriyle ikili bir dosyaya yazılır. Açılırken her alan denetlenir. Bozuk dosya hata verir.
11. **Temizleme** (`src/cleanup.rs`, `src/cleanup/protection.rs`, `src/trash.rs`): Kurallar öğenin adına, bulunduğu klasöre ve yanındakilere bakar, örneğin `target` yanında `Cargo.toml` arar. Ayrı bir listedeki yollar hiçbir durumda taşınmaz: sistem, hesabın ana klasörleri, anahtarlar ve parolalar, e-postalar, mesajlar, iCloud Drive, fotoğraf arşivi, programların verileri ve `.git`. Yol, taşımadan hemen önce yeniden denetlenir. Taşımayı sistemin kendisi yapar: macOS'ta Finder'ın kullandığı işlev, Windows'ta kabuk, Linux'ta `gio trash`.
12. **Yapay zekâ asistanları** (`src/mcp.rs`, `src/mcp/reports.rs`): Asistan `atlas-disk --mcp` komutunu kendisi başlatır, standart girdi ve çıktı üzerinden konuşur, port açılmaz. İki araç vardır: `list_disks` ve `--show` konularını veren `disk_report`. Son tarama, bağlantı kapanana kadar bellekte tutulur. Uzun bir tarama 45 saniye sonra sürdüğünü bildirir, sonraki çağrı kaldığı yerden devam eder. Asistan okuduğu raporu kendi sağlayıcısına gönderir.

`packaging/package.sh`, paketi `dist/` altında oluşturur.

Geliştirme kontrolleri: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`. Pencere için son ikisine `--features gui` eklenir.

## Sınırlar

- Windows'ta terminalden açılan pencere, o terminal kapatılırsa kapanır.
- macOS'ta `~/Library` gibi korumalı klasörler, terminale "Tam Disk Erişimi" izni verilmediyse okunamayanlar arasında görünebilir.
- Açılış diskinin tamamı taranırken yalnızca sistemin okuyabildiği klasörlere de rastlanır. Bunlar okunamayan olarak sayılır.
- Harici disklerdeki başka sistemler, hesaplar ve Time Machine yedekleri klasör adlarından tanınır.
- Windows'ta USB belleklerin Geri Dönüşüm Kutusu yoktur, bu yüzden üzerlerindeki öğeler taşınamaz. Program bunu söyler ve öğeyi yerinde bırakır.
- iCloud'da duran, bu bilgisayara indirilmemiş klasörlerin listelenmesi, macOS'un bu listeleri indirmesine yol açabilir.
- APFS veya Btrfs kopyaları (clone) ortak blokları paylaşsa bile her kopya tam boyutuyla sayılır. Anlık görüntüler ve silinmiş ama açık duran dosyalar görünmez. Toplam bu yüzden `df` ile aynı olmayabilir.
- Terminaldeki treemap yalnızca açık klasörün bir düzeyini çizer. İç içe görünüm, halka, renk kipleri ve yakınlaşma yalnızca pencerede vardır. Bir hücreye sığmayan küçük girdiler kutu olarak görünmez ama listede yer alır.
- Kutuların alanı karakter hücrelerine yuvarlandığı için oranlar yaklaşıktır. Kesin değerler listededir.
- Bütün ağaç bellekte tutulur. Linux'ta yaklaşık 190 bin dosyalık bir taramada bellek kullanımı 53 MiB oldu. Milyonlarca dosyada bu oranda artar.
- Sistemin yol uzunluğu sınırını (Linux'ta 4096, macOS'ta 1024 bayt) aşan klasörler okunamayan olarak sayılır.
- Pencere boyutunun değiştiği anda basılan bir tuş, kullanılan `crossterm` kütüphanesinin davranışı nedeniyle bir sonraki tuşa kadar işlenmeyebilir.
- Elle seçilen renk kaydedilmez, pencere yeniden açılınca sistemin teması geçerlidir.
- Pencere açıkken ekran kartı sürücüsü kendi önbelleğini yazabilir (Linux'ta `~/.cache/mesa_shader_cache`). Program bunu denetlemez. Terminal kullanımında hiçbir şey yazılmaz.
- Klasör ve dosya seçme pencereleri Linux'ta masaüstü portalı ister.
- Arama kutusu basittir: imleç hep sondadır, metin seçilemez ve Çince gibi dillerin giriş yöntemleri desteklenmez. En büyük 1000 eşleşme listelenir.
- Pencerede haritada 24 pikselkareden, halkada tam turun yaklaşık binde birinden küçük kalan girdiler çizilmez, yerleri boş kalır. Halka en çok 5 düzey gösterir. Daha derine tıklayarak inilebilir.
- Yakınlaşma yalnızca açık çizimde görünen klasörler arasında olur. Uzak bir klasöre atlanınca görünüm doğrudan değişir.
- Temizleme grupları ada ve yere bakan bir ipucudur. 1 MiB'tan küçük öğeler listelenmez, kalması gerekenler 100 MiB'tan itibaren gösterilir.
- Yer, Çöp Sepeti boşaltılınca açılır. Program sepeti boşaltmaz.
- Uygulama taşınınca `~/Library` içindeki ayarları ve verileri kalır. macOS'ta çalışan bir uygulama taşınmaz. Bazı klasörler "Tam Disk Erişimi" ister veya sisteme aittir, bu durumda bir ileti gösterilir.
- Kaydedilmiş taramada, tarama sürerken ve süzgeç açıkken taşıma yapılamaz, çünkü liste gidecek her şeyi göstermez. Terminal yalnızca listeyi gösterir.
- Linux'ta Çöp Sepeti için `gio` komutu gerekir. Çoğu masaüstüyle birlikte gelir.
- Aynı içerik araması 1 MiB'tan küçük dosyalara bakmaz. APFS kopyaları gerçekte ortak blok paylaşıyorsa birini silmek yer açmayabilir. Buluttan indirilmemiş dosyaları okumak onların indirilmesine yol açabilir. Süzgeç veya tarama değişince sonuç silinir, arama yeniden başlatılmalıdır.
- Karşılaştırma yalnızca aynı klasörün taramaları arasında yapılır. Taşınan veya adı değişen dosya bir yerde silinmiş, öbüründe yeni görünür.
- Kaydedilmiş tarama yalnızca yazıldığı tür sistemde açılır: Windows'ta yazılan Windows'ta, macOS veya Linux'ta yazılan bu ikisinde.
- Kayıt dosyası şifresizdir ve bütün dosya adlarını içerir. Yaş, son değişiklik zamanından (mtime) hesaplanır ve tarihler UTC'dir.
- Terminalde program fareyi kullandığı için metin seçmek çoğu terminalde `Shift` (macOS Terminal'de `Fn`, iTerm2'de `Option`) basılı tutularak yapılır. Boyutlar 1024 tabanlıdır (KiB, MiB). Finder 1000 tabanlı gösterdiği için sayılar farklı görünür.
- Yanıt vermeyen bir ağ diskinde düz mod bekler. `Ctrl-C` ile durdurabilirsiniz.
