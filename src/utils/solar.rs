use std::f32::consts::PI;

/// Solar position result
#[derive(Debug, Clone, Copy)]
pub struct SunPosition {
    /// Azimuth angle in degrees (0 = North, 90 = East, 180 = South, 270 = West)
    pub azimuth: f32,
    /// Altitude angle in degrees (0 = horizon, 90 = directly overhead)
    pub altitude: f32,
}

/// Calculate sun position based on hour of day and latitude
///
/// Uses simplified solar position equations suitable for visualization.
/// hour: 0-24 (solar time, 12 = solar noon)
/// day_of_year: 1-365
/// latitude: degrees (-90 to 90)
pub fn calculate_sun_position(hour: f32, day_of_year: u32, latitude: f32) -> SunPosition {
    let lat_rad = latitude * PI / 180.0;

    // Solar declination (Earth's axial tilt effect through the year)
    // Ranges from -23.45° (winter solstice) to +23.45° (summer solstice)
    let declination = 23.45 * (360.0 / 365.0 * (day_of_year as f32 - 81.0) * PI / 180.0).sin();
    let decl_rad = declination * PI / 180.0;

    // Hour angle: sun's east-west position
    // 0 at solar noon, negative in morning, positive in afternoon
    // 15 degrees per hour (360° / 24h)
    let hour_angle = 15.0 * (hour - 12.0);
    let ha_rad = hour_angle * PI / 180.0;

    // Solar altitude (elevation above horizon)
    let sin_alt = lat_rad.sin() * decl_rad.sin() + lat_rad.cos() * decl_rad.cos() * ha_rad.cos();
    let altitude = sin_alt.asin() * 180.0 / PI;

    // Solar azimuth
    let cos_az = (decl_rad.sin() - altitude.to_radians().sin() * lat_rad.sin())
                 / (altitude.to_radians().cos() * lat_rad.cos());

    // Clamp to valid range for acos
    let cos_az = cos_az.clamp(-1.0, 1.0);
    let mut azimuth = cos_az.acos() * 180.0 / PI;

    // Adjust azimuth based on hour angle (morning vs afternoon)
    if hour_angle > 0.0 {
        azimuth = 360.0 - azimuth;
    }

    SunPosition { azimuth, altitude }
}

/// Calculate shadow direction and length from sun position
/// Returns (direction_radians, length_multiplier)
/// direction: angle from gnomon base where shadow points (0 = North)
/// length: multiplier for gnomon height (1.0 = same length as gnomon)
pub fn calculate_shadow(sun: &SunPosition, gnomon_height: f32) -> Option<(f32, f32)> {
    // No shadow if sun is below horizon
    if sun.altitude <= 0.0 {
        return None;
    }

    // Shadow points opposite to sun's azimuth
    let shadow_direction = (sun.azimuth + 180.0) % 360.0;
    let shadow_dir_rad = shadow_direction * PI / 180.0;

    // Shadow length = height / tan(altitude)
    // Longer shadows when sun is low, shorter when high
    let alt_rad = sun.altitude * PI / 180.0;
    let shadow_length = gnomon_height / alt_rad.tan();

    // Clamp shadow length to reasonable maximum
    let shadow_length = shadow_length.min(gnomon_height * 10.0);

    Some((shadow_dir_rad, shadow_length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solar_noon() {
        // At solar noon, sun should be roughly south (in northern hemisphere)
        let pos = calculate_sun_position(12.0, 172, 45.0); // Summer solstice at 45°N
        assert!(pos.altitude > 60.0); // Sun should be high
        assert!(pos.azimuth > 170.0 && pos.azimuth < 190.0); // Roughly south
    }

    #[test]
    fn test_shadow_at_noon() {
        let pos = calculate_sun_position(12.0, 172, 45.0);
        let shadow = calculate_shadow(&pos, 10.0);
        assert!(shadow.is_some());
        let (_, len) = shadow.unwrap();
        assert!(len < 10.0); // Shadow shorter than gnomon at high sun
    }
}
