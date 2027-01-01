FS Opendata Scenery 1.3.0
Terrain, street lights and obstacles from open data for MSFS 2024
Design and development: redzikowski.com

==============================================================================
 WHAT'S INSIDE
==============================================================================

  FSOpendataScenery_1.3.0_x64-setup.exe   Windows program (installer)
  README.txt                              this file

FS Opendata Scenery is a standalone Windows program that MAKES scenery
packages for the Community folder. Do not put this ZIP or the program
in your Community folder.

==============================================================================
 1. INSTALL
==============================================================================

1. Run FSOpendataScenery_1.3.0_x64-setup.exe and follow the installer.
   If Windows SmartScreen warns about the file: More info -> Run anyway.
2. Start FS Opendata Scenery. Your MSFS 2024 installation, the Community
   folder and the MSFS 2024 SDK are detected automatically. You can change
   them in Settings.

==============================================================================
 2. MSFS 2024 SDK (needed to compile packages)
==============================================================================

The SDK is free. In MSFS 2024 turn on Developer Mode, then open
Help -> SDK Installer and install it. Restart FS Opendata Scenery
afterwards.

Without the SDK the app still writes the complete project sources, which
you can build later in Developer Mode.

Close the simulator while a package is being built: fspackagetool starts
its own copy of MSFS in the background.

Microsoft Store version: at the end of every build the Xbox app shows
"An error occurred while launching the game... Error code: (0x0)".
That is normal - the app detects the finished package and carries on.
Just close the window.

==============================================================================
 3. FIRST SCENERY IN FIVE MINUTES
==============================================================================

1. Home -> New project. Draw a rectangle or polygon on the map, search for
   a town, or take a circle around an airport.
2. Terrain -> Compute terrain. The sources are picked for your location:
   national LiDAR (GUGiK in Poland, AHN in the Netherlands, ČÚZK in
   Czechia, USGS 3DEP in the USA), Mapterhorn with LiDAR for most of
   Europe, Japan and New Zealand, 30 m data elsewhere, or your own
   GeoTIFF, ASC, XYZ or HGT files.
3. Lights -> Place lights. Real street lamps and lit roads come from
   OpenStreetMap.
4. Objects -> obstruction lights, lighthouses and tree removal (optional).
5. 3D preview -> check everything by night and by day.
6. Build -> Build and install. Start MSFS and fly to your area at night.

Tip: before a big area, use "Build and install test" in the Build view.
It places three lamps of every category, an obstruction light and a
lighthouse in the middle of the area. If the lamps look too bright or too
dark, use Brighter / Dimmer in the Lights view.

==============================================================================
 4. TINKER WITH THE PACKAGE YOURSELF
==============================================================================

Every build writes a complete MSFS 2024 SDK project: PackageDefinitions,
PackageSources\scenery (terrain rectangles, lights, tree exclusions as
XML) and PackageSources\modelLib (lamp models). Open the project XML in
MSFS 2024 Developer Mode -> Project Editor to edit it by hand and rebuild.
Build view -> "SDK sources" opens the folder.

==============================================================================
 5. UPDATES - YOU ONLY DOWNLOAD ONCE
==============================================================================

The program checks for a new version at startup ("Check for updates" in
Settings) and installs it in place. Your projects and settings stay.

==============================================================================
 6. FOR SUPPORTERS: ACTIVATION WITH A CODE FROM AN E-MAIL
==============================================================================

The program is made for the people who support it. Anyone can download it,
but it cannot be activated without a code sent by e-mail. Access is for
people who have supported the project:

  https://buycoffee.to/adamredzikowski
  https://paypal.me/AdamRedzikowski

Put your e-mail address in the message, or send it to
kontakt@redzikowski.com. One access works in LiDAR Terrain Manager,
OpenTakeoff, FS Addon Toolkit and FS Opendata Scenery.

==============================================================================
 7. HELP AND FEEDBACK
==============================================================================

- In the app: Settings -> Report a problem or suggest a feature
- Website: https://redzikowski.com/portfolio/fsopendatascenery

Map data (c) OpenStreetMap contributors (ODbL). Elevation data: Mapterhorn
(sources: mapterhorn.com/attribution), AHN (CC0), CUZK, USGS 3DEP, GUGiK,
Copernicus DEM (c) DLR e.V., (c) Airbus Defence and Space, ESA,
AWS Terrain Tiles (Mapzen / AWS Open Data). Airports: OurAirports.
Microsoft Flight Simulator is a trademark of Microsoft Corporation.
FS Opendata Scenery is an independent project and is not affiliated with
Microsoft or Asobo Studio.
