# Making LiDAR terrain with FS Opendata Scenery

A practical guide for MSFS 2024, from choosing the area to testing it in the sim.
Polish version: [PORADNIK-LIDAR.md](PORADNIK-LIDAR.md).

## 1. The short version

1. **Area** – draw the area, or use *Around an airport* with a radius of 3–8 km. Put the edges in flat, open terrain where you can, not across a valley or a steep slope.
2. **Terrain** – keep the suggested sources (national LiDAR or Mapterhorn). Pick the grid step from the table below and keep the rectangle size at **256 × 256**.
3. Check the numbers under *Grid*. If the XML is above ~300 MB, open **Split into parts**.
4. **Download data**, then **Compute terrain**. Look at the shaded preview, the 3D view and the elevation profile.
5. **Build** and check it in the sim. Change one setting at a time and build again.

## 2. Grid step and data size

Every height point becomes about 7.5 bytes of XML. The number of points is the area divided by the grid step squared:

| Grid step | Points per km² | XML per km² | Good for |
|---|---|---|---|
| 1 m | 1 000 000 | ~7.5 MB | an airport and its close surroundings (up to ~20–40 km²) |
| 2 m | 250 000 | ~1.9 MB | airport + approach paths, a town (up to ~150 km²) |
| 3 m | 111 000 | ~0.8 MB | a region around a city |
| 5 m | 40 000 | ~0.3 MB | a large region, an island |

Halving the step makes the data four times bigger. In the sim, 2–3 m already looks very close to 1 m outside the runway area. A 1 m grid is worth it for detailed airport surroundings, dikes, quarries or ski slopes.

**Rectangle size.** Use 256 × 256 (the MSFS maximum). Smaller rectangles (32 or 64) do not add detail. They only make many more rectangles for the same area: at 1 m with 32 × 32 a single km² is over 1000 rectangles. Keep the small sizes for testing.

## 3. No more walls at the border

The sim keeps its own terrain around your area. LiDAR is usually more precise, and the heights at the border do not match exactly, sometimes by several metres. Two settings in *Terrain → Grid* deal with that:

- **Edge transition** (new in 1.2.0, default 150 m): a band **inside** the area where your data gradually turns into a global terrain model (AWS Terrain Tiles, ~30 m), which is close to what MSFS uses. At the very border the terrain is at the height of the surrounding sim terrain, so there is no step. In hilly terrain use 300–500 m. Set it to 0 to turn it off.
- **Blend zone (falloff)** (default 100 m): a band **outside** the area where MSFS itself blends the rectangles into its terrain. It smooths the last few metres.

After computing, the terrain result may show this message: *“At the area border the data is on average X m higher/lower than the global terrain model.”* A few metres usually means the LiDAR uses a different height datum than the sim. The edge transition already evens it out at the border, but read the next section if you have an add-on airport in the area.

## 4. Add-on airports

An airport add-on brings its own flattening and places buildings at fixed heights. If your terrain under it is a few metres higher or lower than the default terrain the add-on was made for, you will see steps around the apron, or floating and buried buildings.

- **Best:** leave the add-on airport **outside** your area: draw a polygon around it, or put it in a gap between parts. The edge transition makes your terrain meet the default terrain smoothly around it.
- **If the airport should be inside:** turn on *Smooth runways* (needs OSM data). If the result shows a height difference at the border, try a **Vertical offset** of the opposite value (for example −3.2 m) and compare in the sim.
- Raise the terrain **Priority** only if another scenery covers the same place and yours should win.

## 5. Large areas: split into parts

*Terrain → Split into parts* shows the rectangles (thin yellow lines) and the proposed parts (orange frames with their size) on the map. Choose the target size of one part (300 MB is a good default) and click **Split into N parts**.

- Every part becomes a separate project with the same settings, and the original project stays unchanged.
- The parts meet exactly on rectangle edges, with no overlap and no seams. The edge transition is applied only on the border of the whole area, so you will not see steps between the parts.
- Compute and build every part. Each one becomes its own package with a number at the end of its name, and you can install all of them at the same time.

## 6. Checking the result

- **Elevation profile** (Terrain view): draw a line across the border. You should see a smooth ramp, not a jump.
- **3D view**: look for spikes (bridges, buildings left in the data) and holes. *Smoothing* of 1–3 m removes noise, and *Fill gaps* fills missing data.
- **In the sim**: first fly over the border and the airport. If something is wrong, change one setting, compute again and build again.

## 7. Troubleshooting

| What you see | What to do |
|---|---|
| A step or “wall” along the border | Make sure *Edge transition* is on, and use 300–500 m in hills. Keep *Blend zone* at 100 m or more. |
| Steps around an add-on airport | Leave it out of the area, or use the vertical offset from the result message. |
| “Too much data” | Use a coarser grid, or *Split into parts*. |
| Bumps on the runway | Turn on *Smooth runways* and download OSM data first. |
| Holes or flat patches | Turn on *Fill gaps*. Check that the national source covers the area (red note in the source list). |
| Lakes not level | Turn on *Flat lakes and ponds* (needs OSM water). |

Questions or ideas: *Settings → Report a problem or suggest a feature* in the app, or an issue on GitHub.
