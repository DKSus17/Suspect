<p align="center"><img src="docs/media/banner.png" width="100%" alt="Suspect"></p>

<p align="center"><strong>Suspect</strong><br>
Windows x64 &nbsp; · &nbsp; NVIDIA ekran kartları &nbsp; · &nbsp; AMD ve Intel: yalnızca Suspect Native</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="README.md">English</a> &nbsp; · &nbsp; <a href="LEEME.md">Español</a> &nbsp; · &nbsp; <strong>Türkçe</strong> &nbsp; · &nbsp; <a href="https://suspect.es/?lang=en">Resmî web sitesi (İngilizce)</a> &nbsp; · &nbsp; <a href="#kurulum">Kurulum</a> &nbsp; · &nbsp; <a href="#vodka-kaydını-aktarma">VODKA kayıtlarını aktarma</a> &nbsp; · &nbsp; <a href="docs/COMPATIBILITY.md">Uyumluluk</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Galeri</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Test sonuçları</a> &nbsp; · &nbsp; <a href="docs/FAQ.md">SSS</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/latest">En güncel sürümü indirin</a></strong><br>
Sürüm notları ve yenilikler için <a href="README.md">İngilizce README</a> dosyasına bakın.</p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a>
  <a href="https://buymeacoffee.com/dksuspect"><img src="docs/buttons/coffee.svg" alt="Support Suspect on Buy Me a Coffee"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

Suspect, oyunun size ait kopyasını iki motorla çalıştıran bir Windows başlatıcısıdır. Motoru başlatıcıdan seçersiniz; yeniden kurulum gerekmez. Ücretsiz ve açık kaynaklıdır. Oyun dosyaları pakete dahil değildir. Projenin adı 2.4.0 sürümüne kadar VIctory Suspect idi.

- **SUSPECT CLASSIC** — 3.0.0 öncesi sürümlerin motoru. Yalnızca NVIDIA kartlarda çalışır ve güvenli seçenek olarak her zaman hazırdır.
- **SUSPECT NATIVE** — Başka bir özgür projenin (GPL-3.0-or-later) Suspect adı, simgesi, görünümü ve metinleriyle değiştirilmiş sürümü. [Emeği geçenler](#lisans-ve-bildirimler) bölümünde bu proje ve yazarları belirtilir. NVIDIA, AMD ve Intel kartlar için kod içerir.

Her motor kendi dosyalarını, önbelleklerini, ayarlarını ve oyun kayıtlarını ayrı tutar.

| | Suspect Classic | Suspect Native |
| --- | --- | --- |
| **Bilgisayar** | 64 bit Windows 10 veya 11 ve AVX2 destekli işlemci (x86-64-v3) | 64 bit Windows. Yalnızca Windows 11'de denedik |
| **Ekran kartı** | NVIDIA GTX 16, RTX 20 veya daha yenisi. GTX 16'da iç mekân ışığı yanlış çıkar: Native kullanın | NVIDIA GTX 16, RTX 20 veya daha yenisi; AMD RX 6000 veya daha yenisi; Intel Arc. GTX 10 ve öncesi, RX 5000, RX 500 ve öncesi çalışmaz. Karttan beklenenler: Direct3D 12 özellik düzeyi 12_0, Shader Model 6.6, resource binding tier 3, tiled resources tier 2, mesh shader ve enhanced barriers (güncel sürücü) |
| **Işın izleme** | Kapalı, hafif veya tam | İsteğe bağlı. DXR 1.1 gerektirir |
| **Oyun** | Size ait kopya. Sürümü desteklenen sürüm değilse başlatıcı sizi uyarır | Aynı |
| **Disk** | Önbellek için yaklaşık 10 GB boş alan. Motorun indirme boyutu yaklaşık 380 MB'tır | Kendi önbellekleri için yer. Başlatıcının indirdiği tek bir dosyadır |

Kartınızın özelliklerini araştırmanız gerekmez: başlatıcı kartı sorgular, her motor için çalışıp çalışamayacağını, çalışamıyorsa nedenini söyler. Native, Resizable BAR gerektirmez; kapalıysa yalnızca bir uyarı görürsünüz.

## Kurulum

1. [Sürümler sayfasından](https://github.com/DKSus17/Suspect/releases/latest) `Suspect-Launcher.exe` dosyasını indirip açın. Programlarımızın hiçbiri imzalı değildir; bu yüzden SmartScreen veya antivirüsünüz uyarı verebilir. Önce [dosyayı doğrulayabilirsiniz](docs/INSTALLATION.md#choose-your-download).
2. **Ayarlar → Oyun klasörü** yolunu izleyip `game_scarlett_master.exe` dosyasının bulunduğu klasörü seçin.
3. **Kitaplık → Sürümler** sayfasını açıp motorunuzu kurun. Suspect Native için SUSPECT NATIVE üzerinde **Yükle** düğmesine basın. Suspect Classic için **Motoru indir** seçeneğini kullanın ve istediğiniz sürümün **Kullanımda** göründüğünü denetleyin. İkisini birden kurabilirsiniz.
4. İlk sayfada **SUSPECT NATIVE** veya **SUSPECT CLASSIC** seçin. Başlatıcı son kullandığınızı hatırlar.
5. **Oyna** düğmesine basın. Classic'te önce **Grafikler** sayfasında profilinizi gözden geçirin: ilk açılışta gölgelendiriciler hazırlanır ve bu işlem **30 dakika veya daha uzun** sürebilir. Native'de ilk açılış, oyunun programlarını kendi oyun dosyalarınızdan oluşturur. Bu hazırlık uzundur ve ikinci açılışta da sürebilir. Ölçtüğümüz tek seride (Ryzen 5 5600X, RTX 3070), arka plan derlemesini durdurduktan sonra ilk açılış yaklaşık 12,5 dakika, ikincisi yaklaşık 13 dakika daha sürdü. Yapılacak iş kalmayınca sonraki açılışlar 7 ila 9 saniye sürdü. Sizin bilgisayarınızda süre farklı olabilir.

**Eski bir sürümden mi yükseltiyorsunuz?** Önce başlatıcıyı güncelleyin, sonra **Kitaplık → Sürümler** sayfasından istediğiniz motoru kurun. Classic'e ait her şey korunur. Ayrıntılar ve ad değişiklikleri için [İngilizce README](README.md#get-started) ve [kurulum kılavuzuna](docs/INSTALLATION.md) bakın.

**Classic'i elle mi kuruyorsunuz?** [Sürümler sayfasındaki](https://github.com/DKSus17/Suspect/releases/latest) motor ZIP dosyasını arşivden çıkarmadan başlatıcının yanına koyun ve **Sürümler** sayfasında **Yerel ZIP ekle** seçeneğini kullanın.

**Linux'ta Radeon mu kullanıyorsunuz?** Linux başlatıcısı Suspect Native'i kurar ve Radeon ile Intel kartlarda da Proton ile başlatır. Deneyseldir ve Linux'ta kendimiz denemedik. [Adımlar ve bilinen sorunlar](docs/INSTALLATION.md#linux)

[Kurulum kılavuzu](docs/INSTALLATION.md) · [Sorun giderme](docs/TROUBLESHOOTING.md) · [Linux (deneysel)](launcher/linux/README.md) — bağlantı verilen kılavuzlar İngilizcedir.

### Oyun kayıtları

Her motorun kendi oyun kayıtları vardır. **Kitaplık → Kayıtlı oyunlar** sayfası kullanılan motorun kayıtlarını gösterir. Buradan diğer motorun kayıtlarını getirebilir veya bunları ona aktarabilirsiniz; üzerine yazılacak kayıtlar daha yeniyse sizi uyarır. Üzerine yazılan kayıtlar önce kopyalanır, kaynak kayıtlar yalnızca okunur.

### DLSS, FSR ve DLSS 5

**Suspect Native** — NVIDIA RTX kartlarda: DLSS Super Resolution, DLAA, Ray Reconstruction ve Reflex; RTX 40 ve 50'de ayrıca DLSS kare üretimi. Her kartta: FSR ile ölçekleme ve FSR (2x, deneysel), Intel XeSS (2x, Intel kartlarda 4x'e kadar) veya yerleşik MVFG (2x-6x, deneysel) ile kare üretimi. XeSS, Native'de ölçekleyici olarak bulunmaz. NVIDIA, AMD ve Intel dosyaları Native'in parçası değildir. NVIDIA kartta Classic'in bir sürümü kurulduğunda başlatıcı o sürümün dosyalarını Native'e verir: DLSS, Ray Reconstruction, kare üretimi, Streamline ve Classic 3.0.0'dan itibaren kartınıza uygun DLSS 5 dosyası. Classic'i silseniz de Native bunları saklar. Classic yoksa ve AMD ile Intel dosyaları için, Native kullanımdayken **Grafikler** sayfasında **DLSS ve FSR dosyaları** bölümü bulunur: Native bunları NVIDIA, AMD veya Intel'in GitHub'ından indirip doğrular.

| Kartınız | Native'de ölçekleme | Native'de kare üretimi |
| --- | --- | --- |
| **RTX 50** | DLSS veya FSR | DLSS, FSR, XeSS veya MVFG |
| **RTX 40** | DLSS veya FSR | DLSS, FSR, XeSS veya MVFG. Dikey eşitleme kapalıyken 3x ve üzeri DLSS, Suspect Native'e yerleşik kilit açıcıyı kullanır; bu Darner'dan gelir ve NVIDIA'nın resmî yöntemi değildir |
| **RTX 20 ve 30** | DLSS veya FSR | FSR, XeSS veya MVFG. DLSS yalnızca kendi MFG Unlocker aracınızla; Suspect bunu ne içerir ne indirir |
| **Native çalıştırabilen diğer kartlar** | FSR | FSR, XeSS veya MVFG |

Elimizde yalnızca RTX 3070 var: diğer satırları kendimiz denemedik. Kendi kartımızda nelerin denendiği [sonuçlarda](TEST_RESULTS.md) yazar.

**Suspect Classic** — DLSS, Ray Reconstruction, Frame Generation, Reflex, Streamline ve RTX 50 için NVIDIA'nın DLSS 5 modeli motorla birlikte gelir. Ayrıca bir şey indirmeniz veya içe aktarmanız gerekmez. Bunlar lisansları dahil NVIDIA'ya ait 13 dosyadır; değiştirilmemiştir ve NVIDIA'nın kendi lisansına tabidir.

| Classic'te kartınız | Ölçekleme | Kare üretimi | DLSS 5 (deneysel) |
| --- | --- | --- | --- |
| **RTX 50** | DLSS | NVIDIA | Dahil. RTX 50 kartımız olmadığı için çalıştığını görmedik |
| **RTX 40** | DLSS | NVIDIA | Başlatıcının hazırladığı openNR derlemesiyle |
| **RTX 20 ve 30** | DLSS | Yerleşik MVFG | Başlatıcının hazırladığı openNR derlemesiyle |
| **GTX 16** | FSR | Belgelenmiş bir mod yok | Kullanılamaz |

Suspect Classic'te RTX kartlı yeni kurulumda Ray Reconstruction baştan açıktır. DLSS 5 ise siz başlatıcıda **Grafikler** sayfasından veya oyunda **F10 → NVIDIA ve ölçekleme** bölümünden açana kadar kapalı kalır. openNR derlemesi, NVIDIA modelinin [openNR](https://github.com/clshortfuse/openNR) (MIT) ile değiştirilmiş hâlidir; openNR bu projenin parçası değildir. Motor paketi yalnızca farklı olan kısımları getirir, başlatıcı derlemeyi bilgisayarınızda oluşturur. NVIDIA 610.88 veya daha yeni sürücü gerekir. [Kartlar hakkında ayrıntılar](docs/COMPATIBILITY.md)

### Denenen donanım

Tek bir bilgisayarımız var: Windows 11, Ryzen 5 5600X ve 8 GB'lık RTX 3070.

### Linux

Hâlâ deneyseldir. Test edenler Suspect Native'i Radeon ve NVIDIA kartlarla denedi: Radeon'da yaklaşık 5 FPS ile çalışıyordu; bunun için bir test edicinin düzeltmesi artık başlatıcımızla kendiliğinden açılır, ancak doğrulamadık. NVIDIA kartta ekran kartını durdurabilir ve takılır; bunun henüz bir çözümü yok.

### Bilinen sorunlar

Liste sürümden sürüme değişir; güncel hâli için [İngilizce README](README.md#known-issues) dosyasına bakın.

- RTX 40 veya 50 kartımız olmadığı için Suspect Native'de DLSS kare üretimini bu kartlarda görmedik.
- Suspect Native'in ilk oturumunda takılmalar olabilir, çünkü hazırlığın bir kısmı siz oynarken yapılır.
- Suspect Native'de XeSS ölçekleyici olarak bulunmaz.
- Suspect Native'de MVFG kullanılırken kenarlar ve ince nesneler bulanıklaşabilir veya titreyebilir.
- Intel Arc kartlarda Suspect Native yavaştır: tek ölçümümüzde Arc B580, 1080p'de yaklaşık 25 FPS'de kaldı. Işın izleme açıkken ışık yanlıştır. Gün batımında bazı yerler fazla parlaktır.
- DLSS veya FSR ile Suspect Native'de uzaktaki elektrik telleri yıpranmış ya da kesik görünebilir.
- Suspect Native'de lambaların ışın izlemeli gölgeleri Ultra'dayken aydınlık duvarlarda beyaz ve siyah noktalar, gölge kenarında basamaklar görülebilir.
- MVFG ile hareket eden diğer araçların altında hâlâ açık renk bir şerit görülebilir ve size çok yakın tabelalar bozuk çıkar.
- RTX 50'de Suspect Native'de araba ön camı tuhaf görünebilir.
- Suspect Native'de 3840x2160 çözünürlükte, kare üretimini oynarken açarsanız arayüz göstergeleri titreyebilir veya çift görünebilir. Oyunu bir kez yeniden başlatın.
- Suspect Native'de 8 GB'lık kartta 4K'da FSR kare üretimi kare hızını çok düşürür. 1080p'de iyi çalışır.
- Series X çok bellek kullanır. 16 GB belleği olan bilgisayarımızda Classic ile yedi geçişli test Windows'ta neredeyse hiç boş bellek bırakmadı: diğer programları kapatın.
- Series X, 4K ekran olmadan doğrulanmadı.
- Suspect Classic'te çok hızlı sürüş takılmalara yol açar.
- Suspect'in veri klasörü mods, plugins veya mfg adlı bir klasörün içindeyse VIrage, Suspect Classic ile başlamaz.
- Suspect Native'de VIrage kendi ayarlarıyla, oynarken gördüğünüzden çok daha düşük değerler verebilir. Bu, performans testinin ölçüm biçiminden kaynaklanır; oynarken olmaz. Classic'te görmedik.

Suspect Classic'te:

- Gece pembe kareler ve titreme hâlâ görülebilir.
- Kare üretimi açıkken gölgeler çift çıkabilir ve simgeler sıçrayabilir. Rahatsız ederse F10'dan kapatın.
- En iyi görüntü ön ayarını yalnızca 8 GB ile deneyebildik. Kartınızda daha fazlası varsa nasıl çalıştığını bize bildirin.
- Her mini oyunun klavye ve fareyle bitirilip bitirilemeyeceğini bilmiyoruz.
- Beer RR artık 8 ve 10 GB kartlarda çalışabiliyor. Yansımalar yanlış görünürse veya oyun takılırsa F10'dan kapatın.

[Gördüklerinizi bize bildirin](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) (İngilizce form)

## Özellikler

Bunlar Suspect Classic'in ve başlatıcının özellikleridir. Suspect Native'in oyun içinde **F1** ile açılan kendi menüsü vardır; Native kullanımdayken başlatıcının Grafikler, Ekran, NVIDIA, Performans ve Kontroller sayfalarında Native'in kendi seçenekleri ve tuşları bulunur. **Performans testi** ve **Modlar** sayfaları ikisi için de geçerlidir.

| [![Başlatıcının ilk sayfası: Native veya Classic motoru, ekran kartı ve Oyna düğmesi](docs/media/v3.0.0/play.webp)](docs/media/v3.0.0/play.webp) | [![Başlatıcının Grafikler sayfası: görüntü modu, dokular, ışın izleme ve görüş mesafesi](docs/media/v3.0.0/graphics.webp)](docs/media/v3.0.0/graphics.webp) |
| :---: | :---: |
| **Oyna** | **Grafikler → Kalite** |
| [![Grafikler sayfasının Gelişmiş sekmesi: ölçekleyici, Ray Reconstruction, DLSS 5 ve gecikme modu](docs/media/v3.0.0/nvidia.webp)](docs/media/v3.0.0/nvidia.webp) | [![Başlatıcının Modlar sayfası: ZIP, klasör veya .asi ve .dll dosyası bırakma alanı](docs/media/v3.0.0/mods.webp)](docs/media/v3.0.0/mods.webp) |
| **Grafikler → Gelişmiş** | **Modlar** |

Görsellerde örnek veriler kullanılmıştır. [Başlatıcının tüm sayfaları](docs/GALLERY.md)

**Görüntü**

- DLSS, Ray Reconstruction, Reflex ve kare üretimi. **Beer RR (Raw Reflections)** RTX kartlarda kullanılabilir.
- Kapalı, hafif veya tam ışın izleme. Ayarlanabilir tepe parlaklığı, kâğıt beyazı ve ton eşlemeli HDR.
- Görüntü modları: Series S, Series X, PS5 Pro, 1080p ve 1440p. Konsollar, 8 GB kartlar ve üst düzey bilgisayarlar için ön ayarlar.
- Gölgeler, yansımalar, su, dokular, çizim mesafesi, trafik, yayalar ve ultra geniş ekran için ayrı seçenekler.

**Ayarlarınızı bulun**

- **Otomatik ayarlama** — F10 → **Bilgisayarıma göre optimize et** bölümünde istediğiniz FPS'i seçip hareketsiz durun. Oyun bilgisayarınızı ölçer ve ayar önerir. **Uygula** düğmesine basmadan hiçbir şey kaydedilmez.
- **Kısa kod olarak ayarlar** — F10 → **Ekran** bölümünden veya başlatıcıda **Ayarlar → Ön ayarlar ve kopyalar** altından kendi kodunuzu kopyalayın ya da başka bir oyuncununkini kullanın.
- **Öncesi ve sonrası tek görüntüde** — F10'da bir değişiklik hazırlayıp **Performans testi** bölümünde **Karşılaştır** düğmesine basın. Oynarken ikisi arasında geçmek için **F3** tuşunu kullanın.
- **Görüntüyü bozan seçeneği bulun** — F10 → **Görüntü** bölümünde oyun her seferinde birkaç seçeneği değiştirip daha iyi görünüp görünmediğini sorar.

**Oynanış**

- DualSense desteği: dokunsal geri bildirim, uyarlanabilir tetikler, hoparlör ve ışık çubuğu.
- Classic'in yeni kurulumlarında bilgisayar tuş düzeni (Space zıplar, Shift koşar, Ctrl çömelir, R şarjör değiştirir), kendi tuşlarınız, klavyeyle sürüş ve kumanda ile klavyeyi birlikte kullanma. İlk sayfada **Klavye ve fare** veya **Kumanda** seçin.
- **Kendi modlarınız** — İki motor için tek klasör, her mod için bir anahtar ve soruna hangisinin yol açtığını bulmak için modsuz başlatma. Suspect hiçbir modla gelmez. Hikâye modu için kullanın ve önce kayıtlarınızın kopyasını alın.
- **5.1 ve 7.1 ses** — **Ses çıkışı → Surround (5.1 / 7.1)** seçilene kadar kapalıdır. Bir oyuncu 5.1'in çalıştığını bildirdi.

**Başlatıcı**

- Windows'ta Suspect Native için **shader'ları oyunu açmadan hazırlama** ve **Ayarlar → Kontroller** sayfasından Native'in tuşlarını değiştirme.
- İlk sayfada motor seçici: **SUSPECT NATIVE** ve **SUSPECT CLASSIC**. Başlatıcı her biri için yalnızca kartınızın bildirdiği özellikleri gösterir.
- 13 dil. Motor seçeneklerinin adları İngilizce ve İspanyolcadır.
- Başlatıcı her oturumdan sonra yeni veya değişen kayıtları yedekler. Eski bir kopyayı **Kitaplık → Kayıtlı oyunlar** sayfasından geri yükleyebilirsiniz.
- GitHub Releases üzerinden başlatıcı ve motor güncellemeleri. Suspect Native ayrı güncellenir. Birkaç Classic motorunu saklayıp aralarında geçiş yapabilirsiniz.
- Disk alanı, oturum raporları, performans testleri ve kendi müzikleriniz.

## Oyun sırasında

Bunlar Suspect Classic'in tuşlarıdır. Suspect Native'in <kbd>F1</kbd> ile açılan kendi menüsü vardır.

| Tuş | İşlevi |
| :---: | --- |
| <kbd>F9</kbd> | Kompakt, Gelişmiş, Geliştirici ve gizli görünümler arasında geçer. |
| <kbd>F10</kbd> | Ayarları ve **Bilgisayarıma göre optimize et** bölümünü açar. Özel tuş atamalarınızı buradan denetleyin. |
| <kbd>End</kbd> | Kumandayla oynamak için oyundaki klavye ve fare girişini kapatır. Geri açmak için tekrar basın. |

## VODKA kaydını aktarma

1. Oyunu kapatın. VODKA'da etkin kayıt konumunu **Settings → Launcher → Folders** bölümünden denetleyin. Windows'ta Dosya Gezgini'ne `%APPDATA%\app.skuza.vodka\data\7952987A\saves` yolunu yapıştırmayı deneyin. Özel veya taşınabilir veri klasörü kullanıyorsanız içinde `7952987A\saves` klasörünü arayın. Eski kurulumlar `%LOCALAPPDATA%\larp\data\7952987A\saves` yolunu kullanabilir.
2. `saves` klasörünün tamamını güvenli bir yere kopyalayın. Suspect'te **Kitaplık → Kayıtlı oyunlar** sayfasını açın. Burada zaten ilerlemeniz varsa **Kopya oluştur** seçeneğiyle `Before VODKA` adlı bir kopya alın.
3. **Klasörü içe aktar** seçeneğiyle kopyaladığınız `saves` klasörünü seçin. ZIP olarak yedeklediyseniz **ZIP’i içe aktar** seçeneğini kullanın. Bu işlem etkin kayıtlarınızı değiştirmeden kitaplığa bir kopya ekler. Başlatıcı ardından kopyayı kullanıp kullanmayacağınızı sorar: önce incelemek için **İptal** deyin.
4. **Kopyalar** altında yeni `Imported: …` girdisindeki yuva sayısını denetleyin. **Kullan** seçeneğine basıp onaylayın. **Bu işlem yuvaları birleştirmez, etkin kayıtlarınızın yerine geçer.** Oyunu açıp yükleme menüsünden ilerlemenizi denetleyin.

**Kayıt bulunamadı mı?** Yedeğin içinde `SARC0001~abcdef` gibi adlandırılmış klasörler arayın. Yuvaları içeren üst klasörü veya `saves` klasörünün tamamını seçin. Klasör adlarını değiştirmeyin. Birden fazla profiliniz varsa yalnızca istediğiniz profilin üst klasörünü seçin.

**Geri dönmek için** oyunu kapatın ve **Kopyalar** altında `Before VODKA` yanındaki **Kullan** seçeneğine basın.

## Performans

Bunlar, bugün Suspect Classic olan kendi motorumuzla yapılmış eski ölçümlerdir. 3.0.0 veya sonrasıyla yinelenmediler; sonuçlar bilgisayardan bilgisayara değişir. Suspect Native ile ölçtüklerimiz [sonuçlarda](TEST_RESULTS.md) yer alır.

v1.2.0'da **en yüksek gerçek kare hızını SUSPECT kaydetti**: VODKA'nın %2,43, LMB'nin %15,49 üzerinde. Kare süresindeki dalgalanma en az LMB'deydi.

| Motor | Gerçek FPS ↑ | Büyük kare süresi dalgalanmaları ↓ | 65 ms'yi aşan kareler ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25,98** | 24,70 ms | **4** |
| VODKA 0.8.1 | 25,36 | 32,60 ms | 12 |
| LMB 0.7.0 Experimental | 22,49 | **8,30 ms** | Veri yok |

*Ryzen 5 5600X, 8 GB'lık RTX 3070 ve 16 GB DDR4-3200 bellekte, 1920 × 1080 çözünürlükte, kare üretimi kapalıyken dokuz ortak aralıkta motor başına bir ölçüm.* [Yöntem ve sınırlamalar](TEST_RESULTS.md#nine-interval-comparison) · [PGO'lu ve PGO'suz test](TEST_RESULTS.md#v200-pgo-comparison)

## Sürümler

Tüm sürümler, sürüm notları ve kaynak kodu [sürümler sayfasındadır](https://github.com/DKSus17/Suspect/releases).

[Değişiklik günlüğü](CHANGELOG.md) · [Tüm kılavuzlar](docs/README.md) · [Kaynaktan derleme](docs/BUILDING.md) · [Otomasyon](docs/AUTOMATION.md) · [Test yol haritası](docs/ROADMAP.md)

## Katkıda bulunma

| Ne yapmak istiyorsunuz? | Nereye gitmelisiniz? |
| --- | --- |
| Kurulum yardımı almak | [Sorun giderme](docs/TROUBLESHOOTING.md) · [Fluxer](https://fluxer.gg/yH120KAu) |
| Sorun bildirmek | [Çökme veya hata](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) · [Performans sorunu](https://github.com/DKSus17/Suspect/issues/new?template=03-performance.yml) |
| Sonuçlarınızı paylaşmak | [Performans testi gönderin](https://github.com/DKSus17/Suspect/issues/new?template=04-benchmark.yml) · [Test oturumlarını karşılaştırın](TEST_RESULTS.md) |
| Projeyi geliştirmek | [Özellik önerin](https://github.com/DKSus17/Suspect/issues/new?template=02-feature-request.yml) · [Katkı rehberi](CONTRIBUTING.md) |
| Geliştirmeyi desteklemek | [Buy Me a Coffee üzerinden bahşiş bırakın](https://buymeacoffee.com/dksuspect) |
| Güvenlik açığı bildirmek | [Özel güvenlik bildirimi](https://github.com/DKSus17/Suspect/security/advisories/new) · [Güvenlik ilkesi](SECURITY.md) |

### Proje denetimleri

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml/badge.svg?branch=main" alt="GitHub Pages"></a>
</p>

### Yapay zekâ katkıcıları

[OpenAI Codex](https://github.com/codex); Windows testlerinin düzeltilmesine, GitHub'daki sürüm yayımlama ile VIctory Bogdy'nin otomatikleştirilmesine ve başlatıcı kılavuzlarıyla ekran görüntülerinin güncellenmesine yardımcı oldu.

| Model | Kullanılan akıl yürütme düzeyleri |
| --- | --- |
| Claude Fable 5.2 | Yüksek · En yüksek |
| GPT-6.3 Astra | Yüksek · En yüksek |
| Mythos 5.2 | En yüksek |
| Opus 5.5 | Orta · Yüksek |

## Lisans ve bildirimler

Bu özet bilgilendirme amaçlıdır. Hukuken geçerli olan [LICENSE](LICENSE) dosyası ve İngilizce bildirimlerdir.

Bu projede başka özgür projelerin emeği ve fikirleri vardır. Hepsine teşekkür ederiz.

- **Suspect Native**, TrustNo1 ve katkıcılarının geliştirdiği [Darner](https://git.gtahub.st/TrustNo1/Darner) (GPL-3.0-or-later) projesinin değiştirilmiş bir sürümüdür. Adları, metinleri, pencere ve menü görünümünü, simgeyi ve başlatıcımızdan açılış biçimini değiştirdik; MVFG'yi ve başka eklemeleri yaptık. Darner'ın bir yayını değildir: yazarları onu yapmamıştır ve ondan sorumlu değildir.
- **Suspect Classic**, [larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better) (GPL-3.0-or-later) tabanlıdır; onun ve VODKA'nın sonraki düzeltmelerini içerir.
- **Linux başlatıcısı**, Proton düzeltmeleri ve GitHub denetimleri [klizas](https://github.com/klizas) tarafından [bu projeye gönderilen değişiklik isteklerinde](https://github.com/DKSus17/Suspect/pulls?q=is%3Apr+author%3Aklizas+is%3Amerged) hazırlanmıştır.

Emeği geçenlerin, bileşenlerin ve lisanslarının tam listesi İngilizce olarak şuralardadır: [README'deki liste](README.md#license-and-notices) · [Suspect Classic bildirimleri](engine/NOTICE.md) · [Başlatıcı ve Suspect Native bildirimleri](launcher/NOTICE.md) · [1.x menüsü](legacy/1.x/menu/README.md)

Suspect bağımsız bir projedir. Oyunun geliştiricileri, yayıncıları, Microsoft, NVIDIA, AMD veya Intel ile hiçbir bağlantısı yoktur.
