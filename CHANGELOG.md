# Zmiany

## 1.1.0

- **Mapterhorn** – nowe globalne źródło wysokości: otwarte kafle łączące krajowe modele LiDAR (0,25–5 m w Niemczech, Austrii, Szwajcarii, Francji, Hiszpanii, Włoszech, Skandynawii, Wielkiej Brytanii, krajach Beneluksu, Słowacji, Słowenii, w USA, Japonii, Nowej Zelandii i innych), a gdzie ich brak – Copernicus 30 m. Aplikacja sama sprawdza, jak szczegółowe dane są w okolicy obszaru, i pobiera odpowiedni poziom.
- Nowe krajowe źródła LiDAR obok NMT GUGiK: **AHN** (Holandia, 0,5 m), **ČÚZK DMR 5G** (Czechy, 2 m) i **USGS 3DEP** (USA, 1 m tam, gdzie jest).
- Domyślne źródła i krok siatki zależą od miejsca: w Polsce, Holandii, Czechach i USA krajowy LiDAR i 3 m, w Europie, Japonii i NZ Mapterhorn i 5 m, gdzie indziej 10 m. Na granicy krajów do kolejki trafiają oba źródła krajowe (kontury krajów zamiast prostokątów).
- Uzupełnianie braków korzysta z Mapterhorn, a potem z AWS Terrain Tiles.
- Odporność na zawieszone usługi: zapytanie do WCS/ImageServer ma limit 90 s, a po trzech kolejnych błędach źródło jest pomijane i teren liczy się z następnych (wcześniej niedziałający Geoportal potrafił zatrzymać liczenie na wiele minut). Pobieranie danych kończy się błędem tylko wtedy, gdy zawiodą wszystkie źródła.
- ČÚZK poza Czechami zwraca zera – są traktowane jako brak danych, więc nie psują terenu przy granicy.

## 1.0.4

- Definicja pakietu ma teraz `PackageOrderHint` (`CUSTOM_LOCAL_SCENERY`). Bez niego MSFS 2024 odrzucał pakiet przy walidacji („Empty string for 'package_order_hint' key”) i kompilacja kończyła się błędem, także w wersji Store po zamknięciu symulatora.
- Miniatura do Content Managera ma rozmiar 360×240 wymagany przez MSFS 2024 (było 412×170).
- Gdy kompilacja się nie uda, aplikacja czyta raport walidacji pakietu z SDK i pokazuje jego błędy zamiast ogólnej podpowiedzi.
- Komunikat o nieudanej kompilacji i podpowiedź przy cichym błędzie fspackagetool w języku aplikacji.

## 1.0.3

- MSFS 2024 z Microsoft Store: po kompilacji aplikacja Xbox pokazuje okno „An error occurred while launching the game… Error code: (0x0)”, a fspackagetool kończy się kodem 0x87E50043 (-2015035325). To normalny koniec pracy symulatora, a aplikacja brała go za błąd kompilacji. Teraz sprawdza, czy pakiet powstał w tej kompilacji, i wtedy uznaje ją za udaną.
- Nie trzeba już klikać OK, żeby kompilacja przeszła dalej: gdy symulator ze Store skończy pracę i pakiet jest gotowy, aplikacja sama kończy czekanie fspackagetool. Okno Xbox można zamknąć w dowolnej chwili.
- W interfejsie: na karcie Budowanie (gdy kompilacja idzie przez wersję Store) informacja, że okno błędu Xbox na końcu jest normalne; ten sam opis w pasku postępu podczas kompilacji i powiadomienie po zakończeniu, że okno można zamknąć, bo pakiet jest gotowy.
- Dziennik uprzedza na początku kompilacji w wersji Store, że okno błędu Xbox jest normalne, a gdy pakiet naprawdę nie powstał, podpowiada, co zrobić (także po angielsku). Kod błędu jest pokazywany również szesnastkowo.

## 1.0.1

- Rozpoznawanie SDK do MSFS 2020 (wersje 0.x, np. `C:\MSFS SDK`): aplikacja nie próbuje już nim kompilować (jego fspackagetool uruchamiał MSFS 2020 przez Steam i kończył się kodem 1), tylko pokazuje, że trzeba zainstalować MSFS 2024 SDK. Gdy na dysku są oba, wybiera SDK 2024.
- Gdy fspackagetool zakończy się błędem bez żadnego komunikatu, dziennik podpowiada, co sprawdzić.

## 1.0.0

Pierwsze wydanie.

- Projekty z obszarem rysowanym na mapie, wyszukiwarką miejsc i lotnisk oraz importem KML/GeoJSON/GPX/WKT.
- Rzeźba terenu z NMT GUGiK 1 m, AWS Terrain Tiles, Copernicus GLO-30/90, własnych plików i usług WCS – jako prostokąty z heightmapą MSFS.
- Oświetlenie z OpenStreetMap: latarnie, drogi, ścieżki, parkingi, boiska, perony, stacje paliw, pomosty; lampy ręczne.
- Światła przeszkodowe, latarnie morskie, wycinka roślinności.
- Kompilacja przez MSFS 2024 SDK, instalacja w Community, ZIP, podgląd 3D.
- Wyrównywanie pasów startowych z OSM w nowej rzeźbie terenu.
- Pakiet testowy do kalibracji jasności i kierunku świateł w symulatorze.
- Eksport terenu do GeoTIFF, lista pakietów w Community, przewodnik startowy, cofanie zmian obszaru.
- Aktualizacje i zgłoszenia przez redzikowski.com, polski i angielski interfejs.
