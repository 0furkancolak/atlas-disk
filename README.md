# atlas-disk

Diskte yer kaplayanları görsel gösterir (küçük GrandPerspective). Bir klasörü paralel tarar, sonucu terminalde treemap ve sıralı liste olarak gösterir. Klasörlerin içine girip çıkarak yerin nereye gittiğini bulabilirsiniz.

Program yalnızca okur; hiçbir dosyayı silmez veya değiştirmez.

## Çalıştırma

```sh
cargo install --path .        # atlas-disk komutunu kurar
atlas-disk ~/Projects         # treemap ekranını açar
atlas-disk --plain -n 5 ~     # en büyük 5 klasörü yazar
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
q quit  up/down select  enter open  backspace back
```

Sığmayan adlar `…` ile kısaltılır, sığmayan boyutlar kutuya yazılmaz. Seçili girdinin tam adı en alttaki tuş satırının üstünde görünür.

### Tuşlar

| Tuş | İşlev |
| --- | --- |
| yukarı / aşağı, `k` / `j` | Listede gezinir |
| `PgUp` / `PgDn`, `Home` / `End` | Listede hızlı gezinir |
| `Enter`, sağ ok, `l` | Seçili klasörü açar |
| `Backspace`, sol ok, `h` | Üst klasöre döner |
| `q`, `Esc`, `Ctrl-C` | Çıkar, tarama sürüyorsa iptal eder |

### Seçenekler

| Seçenek | İşlev |
| --- | --- |
| `-p`, `--plain` | Treemap yerine en büyük klasörleri yazar. Çıktı terminal değilse kendiliğinden seçilir. |
| `-n N`, `--count N`, `--count=N` | Düz modda yazılacak klasör sayısı (varsayılan 20) |
| `--all-filesystems` | Klasörün altına bağlanmış başka dosya sistemlerini de tarar |

Çıkış kodları: `0` başarılı, `1` verilen klasör yok veya okunamıyor, `2` hatalı argüman, `130` tarama treemap ekranında iptal edildi. Program sinyalle durdurulursa kabuk iki modda da 128 + sinyal numarasını gösterir: HUP 129, INT 130, QUIT 131, TERM 143.

## Nasıl çalışır

1. **Tarama** (`src/scan.rs`): İşlemci sayısına göre 4 ile 16 arası iş parçacığı ortak bir kuyruktan klasör alır, okur ve bulduğu alt klasörleri kuyruğa ekler.
2. **Boyut**: Dosyanın görünen boyutu değil, diskte ayrılan yer (`st_blocks × 512`) sayılır. Klasörlerin kendi kayıtları da toplama girer; sonuç `du -s` ile aynıdır.
3. **Tekrarlar**: Sabit bağlantılı (hard link) dosya bir kez, yolu alfabetik olarak en küçük olan yerde sayılır; diğerleri `(hard link)` etiketiyle 0 bayt görünür. Aynı klasör iki yerde görünüyorsa (bind mount gibi) bir kez taranır.
4. **Sınırların dışı**: Sembolik bağlantılar izlenmez; yalnızca komutta verdiğiniz klasörün kendisi bağlantı olabilir. Başka dosya sistemleri atlanır ve sayısı bildirilir.
5. **Hatalar**: Okunamayan alt klasörler taramayı durdurmaz; içlerine girildiğinde nedeni yazılır. Sayıları ekranda, ilk 10 tanesinin yolu ve nedeni program bitince görünür.
6. **Yerleşim** (`src/treemap.rs`): Squarified treemap algoritması alanı boyutlarla orantılı kutulara böler. Komşu kutular aynı kenar değerini paylaştığı için hücrelere yuvarlanınca üst üste binmez.

Geliştirme kontrolleri: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`.

## Sınırlar

- **macOS'ta denenmedi.** Program Linux'ta geliştirildi ve çalıştırıldı. macOS (Apple Silicon) için yalnızca kodun derleyici denetiminden (`cargo check --target aarch64-apple-darwin`) geçtiği görüldü. Platforma özgü kod yoktur; aşağıdaki macOS maddeleri de sistemin bilinen davranışına dayanır.
- macOS'ta `~/Library` gibi korumalı klasörler, terminale "Tam Disk Erişimi" izni verilmediyse okunamayanlar arasında görünebilir.
- macOS'ta `/` taranırsa `/Users` ayrı bir birimde olduğu için atlanabilir. Bunun yerine doğrudan `~` veya `/System/Volumes/Data` taranabilir.
- iCloud'da duran, bu bilgisayara indirilmemiş klasörlerin listelenmesi, macOS'un bu listeleri indirmesine yol açabilir.
- APFS veya Btrfs kopyaları (clone) ortak blokları paylaşsa bile her kopya tam boyutuyla sayılır. Anlık görüntüler ve silinmiş ama açık duran dosyalar görünmez; toplam bu yüzden `df` ile aynı olmayabilir.
- Treemap yalnızca açık klasörün bir düzeyini çizer. Bir hücreye sığmayan küçük girdiler kutu olarak görünmez ama listede yer alır.
- Kutuların alanı karakter hücrelerine yuvarlandığı için oranlar yaklaşıktır; kesin değerler listededir.
- Bütün ağaç bellekte tutulur. Linux'ta yaklaşık 190 bin dosyalık bir taramada bellek kullanımı 53 MiB oldu; milyonlarca dosyada bu oranda artar.
- Sistemin yol uzunluğu sınırını (Linux'ta 4096, macOS'ta 1024 bayt) aşan klasörler okunamayan olarak sayılır.
- Pencere boyutunun değiştiği anda basılan bir tuş, kullanılan `crossterm` kütüphanesinin davranışı nedeniyle bir sonraki tuşa kadar işlenmeyebilir.
- Fare desteği, yeniden tarama, arama ve sonucu kaydetme yoktur. Boyutlar 1024 tabanlıdır (KiB, MiB); Finder 1000 tabanlı gösterdiği için sayılar farklı görünür.
- Yanıt vermeyen bir ağ diskinde düz mod bekler; `Ctrl-C` ile durdurabilirsiniz.
