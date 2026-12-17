# Teren z LiDAR w FS Opendata Scenery

Praktyczny poradnik do MSFS 2024: od wyboru obszaru do sprawdzenia w symulatorze.
English version: [LIDAR-GUIDE.md](LIDAR-GUIDE.md).

## 1. W skrócie

1. **Obszar** – narysuj obszar albo użyj *Wokół lotniska* z promieniem 3–8 km. Jeśli się da, prowadź brzeg przez płaski, otwarty teren, a nie w poprzek doliny czy stromego zbocza.
2. **Teren** – zostaw proponowane źródła (krajowy LiDAR albo Mapterhorn). Krok siatki dobierz z tabeli niżej, a rozmiar prostokąta zostaw **256 × 256**.
3. Sprawdź liczby w sekcji *Siatka*. Gdy XML przekracza ~300 MB, otwórz **Podział na części**.
4. **Pobierz dane** i **Policz teren**. Obejrzyj podgląd z cieniowaniem, widok 3D i profil wysokości.
5. **Zbuduj** pakiet i sprawdź go w symulatorze. Zmieniaj jedno ustawienie naraz i buduj ponownie.

## 2. Krok siatki i ilość danych

Każdy punkt wysokości to około 7,5 bajta XML. Punktów jest tyle, ile wynosi powierzchnia podzielona przez kwadrat kroku:

| Krok | Punkty na km² | XML na km² | Do czego |
|---|---|---|---|
| 1 m | 1 000 000 | ~7,5 MB | lotnisko i najbliższa okolica (do ~20–40 km²) |
| 2 m | 250 000 | ~1,9 MB | lotnisko ze ścieżkami podejścia, miasto (do ~150 km²) |
| 3 m | 111 000 | ~0,8 MB | region wokół miasta |
| 5 m | 40 000 | ~0,3 MB | duży region, wyspa |

Dwa razy mniejszy krok daje cztery razy więcej danych. W symulatorze 2–3 m poza pasem wygląda prawie jak 1 m. Krok 1 m opłaca się przy dokładnej okolicy lotniska, wałach, kamieniołomach czy stokach narciarskich.

**Rozmiar prostokąta.** Używaj 256 × 256 (maksimum MSFS). Mniejsze prostokąty (32, 64) nie dodają szczegółów. Dają tylko o wiele więcej prostokątów na tej samej powierzchni: przy 1 m i 32 × 32 jeden km² to ponad 1000 prostokątów. Małe rozmiary zostaw do testów.

## 3. Bez ścian na brzegu

Symulator zostawia wokół obszaru własny teren. LiDAR jest zwykle dokładniejszy i wysokości na brzegu się nie zgadzają, czasem o kilka metrów. Służą do tego dwa ustawienia w *Teren → Siatka*:

- **Przejście na brzegu** (nowe w 1.2.0, domyślnie 150 m): pas **wewnątrz** obszaru, w którym dane stopniowo przechodzą w globalny model terenu (AWS Terrain Tiles, ~30 m), bliski temu, którego używa MSFS. Na samym brzegu teren ma wysokość otaczającego terenu symulatora, więc nie ma uskoku. W terenie pagórkowatym ustaw 300–500 m. Wartość 0 wyłącza przejście.
- **Łagodne przejście (falloff)** (domyślnie 100 m): pas **na zewnątrz** obszaru, w którym sam MSFS wtapia prostokąty w swój teren. Wygładza ostatnie metry.

Po policzeniu terenu w wyniku może pojawić się komunikat: *„Na brzegu obszaru dane są średnio o X m wyżej/niżej niż globalny model terenu”*. Kilka metrów zwykle oznacza, że LiDAR ma inny układ wysokości niż symulator. Przejście na brzegu już to wyrównuje, ale jeśli w obszarze jest lotnisko z dodatku, przeczytaj następny punkt.

## 4. Lotniska z dodatków

Dodatek z lotniskiem ma własne spłaszczenia i stawia budynki na stałych wysokościach. Jeśli teren pod nim jest o kilka metrów wyżej lub niżej niż domyślny teren, do którego go zrobiono, zobaczysz uskoki wokół płyty postojowej albo wiszące i zakopane budynki.

- **Najlepiej:** zostaw lotnisko z dodatku **poza** obszarem: narysuj wielokąt wokół niego albo zostaw je w przerwie między częściami. Przejście na brzegu połączy Twój teren z domyślnym bez uskoku.
- **Jeśli lotnisko ma być w środku:** włącz *Równe pasy startowe* (wymaga danych OSM). Jeśli wynik pokazuje różnicę wysokości na brzegu, spróbuj **przesunięcia pionowego** o przeciwnej wartości (np. −3,2 m) i porównaj w symulatorze.
- **Priorytet** terenu podnoś tylko wtedy, gdy inna sceneria obejmuje to samo miejsce, a Twoja ma wygrać.

## 5. Duże obszary: podział na części

*Teren → Podział na części* pokazuje na mapie prostokąty (cienkie żółte linie) i proponowane części (pomarańczowe ramki z rozmiarem). Wybierz docelową wielkość części (300 MB to dobry wybór) i kliknij **Podziel na N części**.

- Każda część staje się osobnym projektem z tymi samymi ustawieniami, a pierwotny projekt zostaje bez zmian.
- Części stykają się dokładnie na krawędziach prostokątów, bez nakładania i bez szwów. Przejście na brzegu liczone jest tylko na granicy całego obszaru, więc między częściami nie ma uskoków.
- Policz i zbuduj każdą część. Każda trafia do osobnego pakietu z numerem na końcu nazwy i wszystkie można zainstalować jednocześnie.

## 6. Sprawdzanie wyniku

- **Profil wysokości** (widok Teren): narysuj linię w poprzek brzegu. Powinna być łagodna rampa, a nie skok.
- **Podgląd 3D**: szukaj szpilek (mosty, budynki w danych) i dziur. *Wygładzanie* 1–3 m usuwa szum, a *Uzupełniaj braki* wypełnia brakujące dane.
- **W symulatorze**: najpierw przeleć nad brzegiem i nad lotniskiem. Jeśli coś jest nie tak, zmień jedno ustawienie, policz teren i zbuduj ponownie.

## 7. Co jeśli…

| Co widać | Co zrobić |
|---|---|
| Uskok albo „ściana” wzdłuż brzegu | Sprawdź, czy *Przejście na brzegu* jest włączone; w pagórkach 300–500 m. *Łagodne przejście* zostaw na 100 m lub więcej. |
| Uskoki wokół lotniska z dodatku | Zostaw je poza obszarem albo użyj przesunięcia pionowego z komunikatu w wyniku. |
| „Za dużo danych” | Większy krok siatki albo *Podział na części*. |
| Garby na pasie | Włącz *Równe pasy startowe* i najpierw pobierz dane OSM. |
| Dziury albo płaskie łaty | Włącz *Uzupełniaj braki*. Sprawdź, czy źródło krajowe obejmuje obszar (czerwona uwaga na liście źródeł). |
| Jeziora nie są płaskie | Włącz *Płaskie jeziora i stawy* (wymaga wód z OSM). |

Pytania i pomysły: *Ustawienia → Zgłoś błąd lub sugestię* w aplikacji albo zgłoszenie na GitHubie.
