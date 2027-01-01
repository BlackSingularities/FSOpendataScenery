# flightsim.to – listing

Everything below is in English, ready to paste into the flightsim.to form
(Manage → General / Versioning / Images / FAQ).

- Screenshots: `docs/flightsimto/screenshots/` (1920×1080, captions at the bottom)
- Poster / cover image: `docs/flightsimto/poster/FSOpendataScenery-poster-1920x1080.png` (4K version next to it)
- Download ZIP: `FSOpendataScenery-1.3.0.zip` = installer from the GitHub release + `README.txt` from this folder
- Regenerating the images: `docs/flightsimto/generator/` (see the comment at the top of each script)

---

## Title

FS Opendata Scenery – terrain, street lights and obstacles from open data for MSFS 2024

## Short description

Make your own scenery add-ons from free open data. Draw an area on the map and the app builds more accurate terrain (national LiDAR for most of Europe, the USA and Japan, 30 m data everywhere else, or your own files), places real street lamps from OpenStreetMap with light pointing down, adds obstruction lights and lighthouses, clears trees from roads and water, and compiles a ready Community package. Free, open source, updates itself.

## Compatibility

Microsoft Flight Simulator 2024

## Category

Utilities / Tools (scenery tool)

## Keywords (Search Keywords)

scenery generator, terrain, mesh, heightmap, lidar, dem, elevation, mapterhorn, ahn, usgs 3dep, europe, usa, street lights, night lighting, openstreetmap, osm, obstruction lights, lighthouse, tree removal, exclusion, community folder, sdk, fspackagetool, poland, utility, tool, free, open source, msfs 2024

---

## Description

**Your area in MSFS 2024: more accurate, and lit like the real thing.**

FS Opendata Scenery is a Windows app that **creates scenery add-ons for the Community folder** from open data. You choose an area on the map, the app downloads free elevation models and OpenStreetMap data, computes better terrain, places lights where they really are, and compiles everything into a package with the official MSFS 2024 SDK tool. No 3D modelling, no XML editing and no GIS software needed.

### Made for supporters

Anyone can download the app, but it cannot be activated without a code sent by e-mail. Access is for people who have supported the project: [buy me a coffee](https://buycoffee.to/adamredzikowski) or [PayPal](https://paypal.me/AdamRedzikowski). Put your e-mail address in the message, or send it to kontakt@redzikowski.com. One access works in four MSFS apps: LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit and FS Opendata Scenery. A code entered in one unlocks the others on that computer.

I make these apps alone, after hours. I put a great deal of time into them with nothing in return, and often got negative ratings instead. In that form the work was no longer worth it, so I keep developing them for the people who support it.

Already using it? Your projects stay on your disk and you can export them from the activation screen without a code.

### How it works

1. **Area**: draw a rectangle, polygon or circle, take a circle around an airport (ICAO), use the outline of a town from the search box, or import KML, GeoJSON, GPX or WKT.
2. **Terrain**: pick and order your elevation sources and press *Compute terrain*.
3. **Lights and objects**: fetch OpenStreetMap data and press *Place lights*.
4. **Build**: preview everything in 3D by night and by day, then build and install the package with one click.

### 🏔️ Terrain

- **Sources in the order you choose.** At every point the first source with data wins:
  - **Mapterhorn**: worldwide. National LiDAR models from 0.25 to 5 m for Germany, Austria, Switzerland, France, Spain, Italy, the UK, the Benelux, the Nordic countries, Poland, Czechia, Slovakia, Slovenia, the USA, Japan, New Zealand and more, and 30 m everywhere else. The app checks how detailed the data around your area is and downloads the right level.
  - **National LiDAR services**, streamed directly: **GUGiK DTM 1 m** (Poland), **AHN 0.5 m** (Netherlands), **ČÚZK DMR 5G 2 m** (Czechia) and **USGS 3DEP** (USA, 1 m where available)
  - **AWS Terrain Tiles** and **Copernicus GLO-30 / GLO-90**
  - **Your own files**: GeoTIFF, ESRI ASCII Grid, XYZ, SRTM HGT, also zipped (for example LiDAR from swisstopo or any other national portal)
  - **Your own WCS 1.0 service**
- **Sensible defaults wherever you are.** The app picks the sources and the grid step from the location of your area: national LiDAR and a 3 m grid in Poland, the Netherlands, Czechia and the USA, Mapterhorn and 5 m in the rest of Europe, Japan and New Zealand, 10 m elsewhere. Areas on a border get both national services.
- **Robust downloads.** If a service is down or does not respond, it is skipped after a few attempts and the terrain is computed from the next sources, so a slow server never blocks your build.
- **More than 20 coordinate systems built in**, no GDAL required: WGS 84, Web Mercator, UTM / ETRS89-UTM, Polish PL-1992 and PL-2000, Swiss LV95/LV03, Dutch RD, British National Grid, SWEREF99, ETRS-TM35FIN, D96/TM, NZTM and more. The system is read from GeoTIFF and `.prj` files.
- MSFS height-map rectangles with no seams: grid step from 1 to 30 m, a smooth transition (falloff) to the default terrain, and priority.
- **No walls at the border.** Near the edge of your area the data gradually turns into a global terrain model close to the MSFS terrain, so LiDAR meets the surrounding terrain without a step. If the data uses a different height datum, the app tells you by how much and suggests a vertical offset.
- **Tiles and parts on the map, one-click split.** See the rectangles your settings will make, and split a large high-resolution area into several packages of the size you choose. The parts meet on tile edges with no overlap and no seams.
- A step-by-step **LiDAR guide**: https://github.com/BlackSingularities/FSOpendataScenery/blob/main/docs/LIDAR-GUIDE.md
- **Runways from OSM are flattened**: the length profile follows the real runway, the cross-section is level, and the edges and thresholds blend in smoothly. No more LiDAR bumps under your wheels.
- Lakes and ponds from OSM are levelled to the water surface, flat tiles and sea are skipped automatically, and you can smooth the result without seams or shift it vertically.
- Shaded preview on the map, an elevation profile tool, statistics and the share of each source.
- Export the computed terrain to **GeoTIFF** (WGS 84, float32) for QGIS or other tools.

### 💡 Street lights

- **Real street lamps from OpenStreetMap** (`highway=street_lamp`). Height, mount (arm, post-top, wall, suspended, floodlight) and colour (sodium, LED, mercury) come from the tags, and the arm is turned over the nearest road.
- **Lit roads** (`lit=yes`) get lamps with spacing, height and side that depend on the road class, with optional lighting for unlit-but-urban streets. Lamps never duplicate the mapped ones and never stand on a carriageway, and sidewalks along a lit street share its lamps instead of getting a second row of poles.
- **Car parks** (a grid of masts), **sports pitches and stadiums** (corner masts with floodlights tilted onto the pitch), **railway platforms**, **fuel stations** and **piers**.
- The light **points downwards from the real height**, and every lamp **stands on the ground**, including on your new terrain.
- Every category has its own height, spacing, colour temperature, intensity, cone, look and arm length. Quick settings give every category one colour or make all lights brighter or dimmer at once.
- Place lamps by hand, exclude single mapped lamps, and export everything to GeoJSON.
- **Lighting test package**: three lamps of every category, an obstruction light and a lighthouse in the middle of your area, in one tiny package. Fly there at night and check brightness and direction in a minute before you build a whole city.

### 🗼 Obstacles and trees

- **Obstruction lights** on masts, chimneys, towers, wind turbines (at hub height), cranes and pylons: steady or flashing, with intermediate levels on tall structures.
- **Lighthouses** with their real colour, period and flash pattern from the `seamark:*` tags.
- An optional simple wind turbine model where the simulator shows none.
- **Tree removal**: exclusion polygons clear autogen trees from roads, railways, water, runways, pitches and car parks.

### 📦 Package

- Procedural glTF models with `ASOBO_macro_light` pointing down; fixtures glow only at night and come with two levels of detail.
- Objects use `altitudeIsAgl`, so they follow the terrain, including your new terrain.
- A complete MSFS 2024 SDK project (package definition, scenery XML, model library and thumbnail), compiled with **`fspackagetool.exe`** with a live log.
- **Install into Community** by copying or as a folder link, uninstall, create a ZIP to share, and export or import whole projects.
- **3D preview** of terrain and lights by night and by day, with height exaggeration.
- The dashboard lists the packages installed in Community (your own and test ones) and can remove them.

### Quality of life

- English and Polish interface; dark, light and AMOLED themes with accent colours
- A short guide on first start and undo for area edits (Ctrl+Z)
- A cache of downloaded data, with its size shown and a clear button
- Built-in updates and a *Report a problem or suggest a feature* form

### Requirements

- Windows 10 or 11 (64-bit) with WebView2, which is built into Windows 11
- **Microsoft Flight Simulator 2024** (Steam or Microsoft Store)
- **MSFS 2024 SDK** to compile packages. It is free: in the simulator turn on *Developer Mode*, then *Help → SDK Installer*. Without the SDK the app still writes the complete project sources, which you can build later in Developer Mode.
- MSFS must be **closed while a package is being built**, because `fspackagetool` starts its own copy of the simulator in the background. With the Microsoft Store version the Xbox app shows *"An error occurred while launching the game… Error code: (0x0)"* at the end of every build. That is normal: the app detects the finished package and carries on, and you can just close the window.

### Installation

1. Download the ZIP and run `FSOpendataScenery_1.3.0_x64-setup.exe`. If Windows SmartScreen warns about the file, choose *More info → Run anyway*.
2. Start **FS Opendata Scenery**. Your MSFS 2024 installation, Community folder and SDK are detected automatically. You can change them in **Settings**.
3. Create a project, choose an area, compute terrain and place lights, then press **Build and install**.
4. Start the simulator and fly to your area.

Do **not** put this app in your Community folder. It is a standalone Windows program; only the packages it builds go there.

### FAQ

**Is this a scenery package?**
No. It is a tool that *makes* scenery packages for any area you choose. The packages are yours to use or share.

**Where does the terrain data come from, and how good is it?**
From free national LiDAR models wherever they exist: through Mapterhorn for most of Europe, the USA, Japan and New Zealand (0.25–5 m), and directly from GUGiK (Poland, 1 m), AHN (Netherlands, 0.5 m), ČÚZK (Czechia, 2 m) and USGS 3DEP (USA). Elsewhere you get 30 m data from Copernicus, or you can add your own LiDAR files.

**Do I need the SDK?**
Only to compile the final package. The free MSFS 2024 SDK is installed from Developer Mode in the simulator. Without it you get the complete project sources.

**My lamps look too bright or too dark.**
Build the lighting test package first, look at it in the sim at night, then use *Brighter* / *Dimmer* in the Lights view. If the arms point away from the road, turn on *Flip lamp arms*.

**Will it conflict with other scenery?**
Terrain rectangles have a priority setting, and you can skip airports that already have a custom add-on by leaving them out of the area. Lights and trees only affect the area you chose.

**I use the Microsoft Store version and an Xbox error window pops up during the build.**
That is normal. The SDK starts the simulator in the background, builds the package and closes it, and then the Xbox app shows *"An error occurred while launching the game… Error code: (0x0)"*. The app checks that the package was built and finishes on its own; just close the window. If a build really fails, the app shows the errors from the simulator's validation report.

**Can I edit the generated package myself?**
Yes. Every build writes a complete MSFS 2024 SDK project (package definition, scenery XML, model library). You can open it in Developer Mode → Project Editor and keep working on it by hand. *Build → SDK sources* opens the folder.

**Does it change the simulator or the files of other add-ons?**
No. It only writes its own package into Community, and only when you choose to install it.

### Feedback

Found a bug or have an idea? Use **Report a problem or suggest a feature** in the app's Settings or leave a comment here. Every report is read.

- Website: https://redzikowski.com/portfolio/fsopendatascenery

*Map data © OpenStreetMap contributors (ODbL). Elevation data: Mapterhorn (sources listed at mapterhorn.com/attribution), GUGiK, AHN (Rijkswaterstaat, CC0), ČÚZK, USGS 3DEP, Copernicus DEM (© DLR e.V., © Airbus Defence and Space, ESA), AWS Terrain Tiles (Mapzen / AWS Open Data). Airports: OurAirports (public domain). Microsoft Flight Simulator is a trademark of Microsoft Corporation. FS Opendata Scenery is an independent project and is not affiliated with Microsoft or Asobo Studio.*

---

## FAQ (Add FAQ)

**Q: Is this a scenery package?**
A: No, it is a Windows tool that makes scenery packages for any area you choose.

**Q: Which simulator does it support?**
A: Microsoft Flight Simulator 2024. Packages are compiled with the MSFS 2024 SDK.

**Q: Do I need the SDK?**
A: Only to compile the final package. It is free: Developer Mode → Help → SDK Installer.

**Q: Where does the terrain come from?**
A: National LiDAR wherever it exists (Mapterhorn for most of Europe, the USA, Japan and NZ, plus GUGiK, AHN, ČÚZK and USGS 3DEP directly), 30 m Copernicus elsewhere, or your own GeoTIFF/ASC/XYZ/HGT files.

**Q: My lamps are too bright or too dark.**
A: Build the lighting test package, check it at night, then use Brighter / Dimmer in the Lights view.

**Q: An Xbox error window appears while building with the Microsoft Store version.**
A: That is normal: the simulator closes after compiling and the Xbox app reports it. The app finishes the build by itself; just close the window.

**Q: Do I have to come back here for every update?**
A: No. The app checks for new versions itself and updates in place.

---

## Version notes – 1.2.0

- **Mapterhorn**, a new worldwide elevation source: open terrain tiles combining national LiDAR models (0.25–5 m in most of Europe, the USA, Japan, New Zealand and more) with a 30 m base everywhere else.
- New national LiDAR sources next to GUGiK (Poland): **AHN** (Netherlands, 0.5 m), **ČÚZK DMR 5G** (Czechia, 2 m) and **USGS 3DEP** (USA, 1 m where available).
- Default sources and grid step now depend on where your area is, not only on Poland.
- A service that is down no longer blocks terrain: it is skipped after a few attempts and the next sources fill in.
- Since 1.0.0: packages carry a package order hint (MSFS 2024 rejected them without one), a 360×240 thumbnail, validation errors are shown when a build fails, and the Microsoft Store build ends cleanly despite the Xbox error window.

---

## Screenshot captions

| File | Caption |
| --- | --- |
| `01-lights-night.png` | Kraków Old Town: 3,143 lights, including 1,751 real street lamps from OpenStreetMap |
| `07-lights-satellite.png` | Real lamp positions over the Main Market Square, on satellite imagery |
| `02-terrain-lidar.png` | LiDAR terrain: Wawel Hill, the Vistula embankments and the old city walls, with the new source list |
| `03-3d-night.png` | 3D preview by night: terrain and every lamp before you build |
| `04-3d-day.png` | 3D preview by day with height exaggeration |
| `05-dashboard.png` | Dashboard: projects, simulator, Community folder and SDK at a glance |
| `06-area.png` | Draw the area, search for a town or airport, or import KML/GeoJSON/GPX |
| `09-terrain-light.png` | Elevation sources in the order you choose, here in the light theme |
| `10-objects.png` | Obstruction lights, lighthouses and tree removal |
| `08-build.png` | Build: readiness checklist, SDK compilation and install into Community |
| `11-settings.png` | Settings: simulator, SDK, cache, themes and language |

*The Kraków project uses real data (OpenStreetMap and GUGiK). The other project names on the dashboard are examples.*
