//! Domyślne źródła wysokości i krok siatki zależnie od miejsca na świecie.
//!
//! Krajowe usługi (GUGiK, AHN, ČÚZK, USGS 3DEP) wybieramy po przybliżonym konturze kraju –
//! prostokąty zasięgu się nakładają (np. Opole leży w prostokącie Czech). Kontury są zgrubne
//! (kilkanaście wierzchołków), więc przy granicy do mozaiki trafia na wszelki wypadek każde
//! źródło, którego kraj obejmuje choć jeden punkt obszaru; poza krajem usługa i tak nie ma danych.

use crate::geo::{point_in_polygon, BBox, LatLon};

const fn ll(lat: f64, lon: f64) -> LatLon {
    LatLon { lat, lon }
}

const POLAND: [LatLon; 22] = [
    ll(54.45, 14.12), ll(54.83, 18.33), ll(54.36, 19.60), ll(54.40, 22.80), ll(53.90, 23.50), ll(52.60, 23.90), ll(52.10, 23.60), ll(51.50, 23.70),
    ll(50.40, 24.10), ll(49.00, 22.60), ll(49.40, 20.90), ll(49.20, 19.40), ll(49.60, 18.80), ll(50.00, 18.00), ll(50.30, 16.90), ll(50.60, 16.20),
    ll(50.90, 14.80), ll(51.40, 15.00), ll(52.10, 14.70), ll(52.80, 14.10), ll(53.40, 14.40), ll(53.90, 14.20),
];

const CZECHIA: [LatLon; 20] = [
    ll(51.05, 14.30), ll(50.85, 15.00), ll(50.65, 16.00), ll(50.40, 16.40), ll(50.20, 16.90), ll(50.10, 17.70), ll(49.95, 18.60), ll(49.50, 18.85),
    ll(49.00, 18.10), ll(48.60, 17.20), ll(48.75, 16.90), ll(48.60, 15.00), ll(48.60, 14.30), ll(48.95, 13.60), ll(49.30, 12.90), ll(49.80, 12.40),
    ll(50.25, 12.10), ll(50.35, 12.70), ll(50.75, 13.50), ll(50.95, 14.00),
];

const NETHERLANDS: [LatLon; 12] = [
    ll(53.60, 6.90), ll(53.20, 7.25), ll(52.20, 7.05), ll(51.85, 6.10), ll(51.20, 6.20), ll(50.75, 6.00), ll(50.75, 5.65), ll(51.25, 5.10),
    ll(51.30, 3.40), ll(51.75, 3.60), ll(52.90, 4.60), ll(53.45, 5.30),
];

/// USA bez Alaski i Hawajów.
const USA: [LatLon; 36] = [
    ll(49.0, -124.8), ll(49.0, -95.15), ll(49.4, -95.15), ll(48.0, -89.5), ll(46.5, -84.5), ll(45.0, -82.5), ll(42.0, -83.0), ll(41.7, -82.5),
    ll(42.9, -78.9), ll(43.6, -79.2), ll(45.0, -74.7), ll(45.0, -71.5), ll(47.4, -69.2), ll(44.8, -66.9), ll(40.5, -73.9), ll(35.2, -75.5),
    ll(30.5, -81.3), ll(25.1, -80.2), ll(24.5, -81.8), ll(25.9, -81.7), ll(29.7, -85.3), ll(30.2, -88.0), ll(29.0, -89.4), ll(29.5, -93.8),
    ll(26.0, -97.1), ll(26.2, -98.3), ll(29.8, -101.4), ll(29.5, -103.0), ll(31.8, -106.5), ll(31.3, -111.0), ll(32.5, -114.8), ll(32.5, -117.1),
    ll(34.4, -120.5), ll(40.4, -124.4), ll(46.3, -124.1), ll(48.4, -124.7),
];

/// Krajowe źródła i ich kontury.
const NATIONAL: [(&str, &[LatLon]); 4] = [("gugik", &POLAND), ("ahn", &NETHERLANDS), ("cuzk", &CZECHIA), ("usgs3dep", &USA)];

/// Obszary, gdzie Mapterhorn ma dane krajowe 0,25–5 m (LiDAR) – tam domyślny krok 5 m,
/// gdzie indziej baza 30 m i krok 10 m. Zgrubne prostokąty.
const DETAILED: [BBox; 7] = [
    // Europa (bez Rosji i Ukrainy, gdzie danych brak)
    BBox { south: 35.0, west: -25.0, north: 71.5, east: 31.5 },
    // Japonia
    BBox { south: 24.0, west: 122.5, north: 46.0, east: 146.5 },
    // Nowa Zelandia
    BBox { south: -47.5, west: 166.0, north: -34.0, east: 179.0 },
    // Izrael i Cypr
    BBox { south: 29.4, west: 32.2, north: 35.8, east: 35.9 },
    // Tajwan
    BBox { south: 21.8, west: 119.9, north: 25.4, east: 122.1 },
    // USA (3DEP)
    BBox { south: 24.3, west: -125.0, north: 49.5, east: -66.8 },
    // Kanada przy granicy z USA (część danych 2 m)
    BBox { south: 42.0, west: -125.0, north: 50.0, east: -52.0 },
];

/// Krajowe źródła, których kraj obejmuje środek albo któryś wierzchołek obszaru.
pub fn national_sources(ring: &[LatLon], center: LatLon) -> Vec<&'static str> {
    NATIONAL
        .iter()
        .filter(|(_, poly)| point_in_polygon(center, poly) || ring.iter().any(|p| point_in_polygon(*p, poly)))
        .map(|(id, _)| *id)
        .collect()
}

/// Domyślna kolejka źródeł: własne pliki, krajowe modele, Mapterhorn.
pub fn default_sources(ring: &[LatLon], center: LatLon) -> Vec<String> {
    let mut out = vec!["files".to_string()];
    out.extend(national_sources(ring, center).into_iter().map(String::from));
    out.push("mapterhorn".into());
    out
}

/// Domyślny krok siatki w metrach.
pub fn default_resolution(ring: &[LatLon], center: LatLon) -> f64 {
    if !national_sources(ring, center).is_empty() {
        3.0
    } else if DETAILED.iter().any(|b| b.contains(center)) {
        5.0
    } else {
        10.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(lat: f64, lon: f64) -> Vec<&'static str> {
        national_sources(&[], LatLon::new(lat, lon))
    }

    #[test]
    fn countries() {
        assert_eq!(at(50.054, 19.935), vec!["gugik"]); // Kraków
        assert_eq!(at(50.67, 17.93), vec!["gugik"]); // Opole – w prostokącie Czech, ale w Polsce
        assert_eq!(at(54.35, 18.65), vec!["gugik"]); // Gdańsk
        assert_eq!(at(50.08, 14.43), vec!["cuzk"]); // Praga – w prostokącie Polski
        assert_eq!(at(49.19, 16.61), vec!["cuzk"]); // Brno
        assert_eq!(at(52.37, 4.89), vec!["ahn"]); // Amsterdam
        assert_eq!(at(51.44, 5.48), vec!["ahn"]); // Eindhoven
        assert_eq!(at(39.74, -104.99), vec!["usgs3dep"]); // Denver
        assert_eq!(at(47.61, -122.33), vec!["usgs3dep"]); // Seattle
        assert!(at(43.65, -79.38).is_empty()); // Toronto
        assert!(at(48.14, 11.58).is_empty()); // Monachium
        assert!(at(51.05, 13.74).is_empty()); // Drezno
        assert!(at(50.85, 4.35).is_empty()); // Bruksela
    }

    #[test]
    fn defaults() {
        let c = LatLon::new(48.14, 11.58);
        assert_eq!(default_sources(&[], c), vec!["files", "mapterhorn"]);
        assert_eq!(default_resolution(&[], c), 5.0);
        let krk = LatLon::new(50.054, 19.935);
        assert_eq!(default_sources(&[], krk), vec!["files", "gugik", "mapterhorn"]);
        assert_eq!(default_resolution(&[], krk), 3.0);
        assert_eq!(default_resolution(&[], LatLon::new(-22.9, -43.2)), 10.0); // Rio
        // Obszar na granicy polsko-czeskiej (Cieszyn) dostaje oba źródła krajowe.
        let ring = [LatLon::new(49.76, 18.60), LatLon::new(49.76, 18.66), LatLon::new(49.72, 18.66), LatLon::new(49.72, 18.60)];
        let s = national_sources(&ring, LatLon::new(49.74, 18.63));
        assert!(s.contains(&"gugik") && s.contains(&"cuzk"), "{s:?}");
    }
}
