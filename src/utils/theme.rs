use std::{io::Cursor, str::FromStr};

use crate::error::Error;
use image::ImageReader;
use material_colors::{color::Rgb, image::extract_color, theme::ThemeBuilder};

pub fn from_image(image: Vec<u8>) -> Result<iced_m3::theme::Theme, Error> {
    let data = ImageReader::new(Cursor::new(image))
        .with_guessed_format()
        .expect("failed to guess image format")
        .decode()
        .expect("failed to decode image")
        .into_rgb8()
        .into_raw()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[red, green, blue]| Rgb::new(red, green, blue))
        .collect::<Vec<_>>();
    let theme = ThemeBuilder::with_source(extract_color(&data)).build();
    let theme = iced_m3::theme::Theme {
        dark: iced_m3::theme::Palette {
            primary: iced::Color::from_str(&theme.schemes.dark.primary.as_hex().to_string())
                .unwrap(),
            on_primary: iced::Color::from_str(&theme.schemes.dark.on_primary.as_hex().to_string())
                .unwrap(),
            primary_container: iced::Color::from_str(
                &theme.schemes.dark.primary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_container: iced::Color::from_str(
                &theme.schemes.dark.on_primary_container.as_hex().to_string(),
            )
            .unwrap(),
            primary_fixed: iced::Color::from_str(
                &theme.schemes.dark.primary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_fixed: iced::Color::from_str(
                &theme.schemes.dark.on_primary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            primary_fixed_dim: iced::Color::from_str(
                &theme.schemes.dark.primary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .on_primary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            inverse_primary: iced::Color::from_str(
                &theme.schemes.dark.inverse_primary.as_hex().to_string(),
            )
            .unwrap(),
            secondary: iced::Color::from_str(&theme.schemes.dark.secondary.as_hex().to_string())
                .unwrap(),
            on_secondary: iced::Color::from_str(
                &theme.schemes.dark.on_secondary.as_hex().to_string(),
            )
            .unwrap(),
            secondary_container: iced::Color::from_str(
                &theme.schemes.dark.secondary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_container: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .on_secondary_container
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            secondary_fixed: iced::Color::from_str(
                &theme.schemes.dark.secondary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_fixed: iced::Color::from_str(
                &theme.schemes.dark.on_secondary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            secondary_fixed_dim: iced::Color::from_str(
                &theme.schemes.dark.secondary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .on_secondary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            tertiary: iced::Color::from_str(&theme.schemes.dark.tertiary.as_hex().to_string())
                .unwrap(),
            on_tertiary: iced::Color::from_str(
                &theme.schemes.dark.on_tertiary.as_hex().to_string(),
            )
            .unwrap(),
            tertiary_container: iced::Color::from_str(
                &theme.schemes.dark.tertiary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_container: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .on_tertiary_container
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            tertiary_fixed: iced::Color::from_str(
                &theme.schemes.dark.tertiary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_fixed: iced::Color::from_str(
                &theme.schemes.dark.on_tertiary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            tertiary_fixed_dim: iced::Color::from_str(
                &theme.schemes.dark.tertiary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .on_tertiary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            error: iced::Color::from_str(&theme.schemes.dark.error.as_hex().to_string()).unwrap(),
            on_error: iced::Color::from_str(&theme.schemes.dark.on_error.as_hex().to_string())
                .unwrap(),
            error_container: iced::Color::from_str(
                &theme.schemes.dark.error_container.as_hex().to_string(),
            )
            .unwrap(),
            on_error_container: iced::Color::from_str(
                &theme.schemes.dark.on_error_container.as_hex().to_string(),
            )
            .unwrap(),
            surface: iced::Color::from_str(&theme.schemes.dark.surface.as_hex().to_string())
                .unwrap(),
            on_surface: iced::Color::from_str(&theme.schemes.dark.on_surface.as_hex().to_string())
                .unwrap(),
            surface_variant: iced::Color::from_str(
                &theme.schemes.dark.surface_variant.as_hex().to_string(),
            )
            .unwrap(),
            on_surface_variant: iced::Color::from_str(
                &theme.schemes.dark.on_surface_variant.as_hex().to_string(),
            )
            .unwrap(),
            surface_container_highest: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .surface_container_highest
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container_high: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .surface_container_high
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container: iced::Color::from_str(
                &theme.schemes.dark.surface_container.as_hex().to_string(),
            )
            .unwrap(),
            surface_container_low: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .surface_container_low
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container_lowest: iced::Color::from_str(
                &theme
                    .schemes
                    .dark
                    .surface_container_lowest
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            inverse_surface: iced::Color::from_str(
                &theme.schemes.dark.inverse_surface.as_hex().to_string(),
            )
            .unwrap(),
            inverse_on_surface: iced::Color::from_str(
                &theme.schemes.dark.inverse_on_surface.as_hex().to_string(),
            )
            .unwrap(),
            background: iced::Color::from_str(&theme.schemes.dark.background.as_hex().to_string())
                .unwrap(),
            on_background: iced::Color::from_str(
                &theme.schemes.dark.on_background.as_hex().to_string(),
            )
            .unwrap(),
            surface_bright: iced::Color::from_str(
                &theme.schemes.dark.surface_bright.as_hex().to_string(),
            )
            .unwrap(),
            surface_dim: iced::Color::from_str(
                &theme.schemes.dark.surface_dim.as_hex().to_string(),
            )
            .unwrap(),
            scrim: iced::Color::from_str(&theme.schemes.dark.scrim.as_hex().to_string()).unwrap(),
            shadow: iced::Color::from_str(&theme.schemes.dark.shadow.as_hex().to_string()).unwrap(),
            outline: iced::Color::from_str(&theme.schemes.dark.outline.as_hex().to_string())
                .unwrap(),
            outline_variant: iced::Color::from_str(
                &theme.schemes.dark.outline_variant.as_hex().to_string(),
            )
            .unwrap(),
        },
        light: iced_m3::theme::Palette {
            primary: iced::Color::from_str(&theme.schemes.light.primary.as_hex().to_string())
                .unwrap(),
            on_primary: iced::Color::from_str(&theme.schemes.light.on_primary.as_hex().to_string())
                .unwrap(),
            primary_container: iced::Color::from_str(
                &theme.schemes.light.primary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_container: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_primary_container
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            primary_fixed: iced::Color::from_str(
                &theme.schemes.light.primary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_fixed: iced::Color::from_str(
                &theme.schemes.light.on_primary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            primary_fixed_dim: iced::Color::from_str(
                &theme.schemes.light.primary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_primary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_primary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            inverse_primary: iced::Color::from_str(
                &theme.schemes.light.inverse_primary.as_hex().to_string(),
            )
            .unwrap(),
            secondary: iced::Color::from_str(&theme.schemes.light.secondary.as_hex().to_string())
                .unwrap(),
            on_secondary: iced::Color::from_str(
                &theme.schemes.light.on_secondary.as_hex().to_string(),
            )
            .unwrap(),
            secondary_container: iced::Color::from_str(
                &theme.schemes.light.secondary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_container: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_secondary_container
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            secondary_fixed: iced::Color::from_str(
                &theme.schemes.light.secondary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_fixed: iced::Color::from_str(
                &theme.schemes.light.on_secondary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            secondary_fixed_dim: iced::Color::from_str(
                &theme.schemes.light.secondary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_secondary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_secondary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            tertiary: iced::Color::from_str(&theme.schemes.light.tertiary.as_hex().to_string())
                .unwrap(),
            on_tertiary: iced::Color::from_str(
                &theme.schemes.light.on_tertiary.as_hex().to_string(),
            )
            .unwrap(),
            tertiary_container: iced::Color::from_str(
                &theme.schemes.light.tertiary_container.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_container: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_tertiary_container
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            tertiary_fixed: iced::Color::from_str(
                &theme.schemes.light.tertiary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_fixed: iced::Color::from_str(
                &theme.schemes.light.on_tertiary_fixed.as_hex().to_string(),
            )
            .unwrap(),
            tertiary_fixed_dim: iced::Color::from_str(
                &theme.schemes.light.tertiary_fixed_dim.as_hex().to_string(),
            )
            .unwrap(),
            on_tertiary_fixed_variant: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .on_tertiary_fixed_variant
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            error: iced::Color::from_str(&theme.schemes.light.error.as_hex().to_string()).unwrap(),
            on_error: iced::Color::from_str(&theme.schemes.light.on_error.as_hex().to_string())
                .unwrap(),
            error_container: iced::Color::from_str(
                &theme.schemes.light.error_container.as_hex().to_string(),
            )
            .unwrap(),
            on_error_container: iced::Color::from_str(
                &theme.schemes.light.on_error_container.as_hex().to_string(),
            )
            .unwrap(),
            surface: iced::Color::from_str(&theme.schemes.light.surface.as_hex().to_string())
                .unwrap(),
            on_surface: iced::Color::from_str(&theme.schemes.light.on_surface.as_hex().to_string())
                .unwrap(),
            surface_variant: iced::Color::from_str(
                &theme.schemes.light.surface_variant.as_hex().to_string(),
            )
            .unwrap(),
            on_surface_variant: iced::Color::from_str(
                &theme.schemes.light.on_surface_variant.as_hex().to_string(),
            )
            .unwrap(),
            surface_container_highest: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .surface_container_highest
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container_high: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .surface_container_high
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container: iced::Color::from_str(
                &theme.schemes.light.surface_container.as_hex().to_string(),
            )
            .unwrap(),
            surface_container_low: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .surface_container_low
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            surface_container_lowest: iced::Color::from_str(
                &theme
                    .schemes
                    .light
                    .surface_container_lowest
                    .as_hex()
                    .to_string(),
            )
            .unwrap(),
            inverse_surface: iced::Color::from_str(
                &theme.schemes.light.inverse_surface.as_hex().to_string(),
            )
            .unwrap(),
            inverse_on_surface: iced::Color::from_str(
                &theme.schemes.light.inverse_on_surface.as_hex().to_string(),
            )
            .unwrap(),
            background: iced::Color::from_str(&theme.schemes.light.background.as_hex().to_string())
                .unwrap(),
            on_background: iced::Color::from_str(
                &theme.schemes.light.on_background.as_hex().to_string(),
            )
            .unwrap(),
            surface_bright: iced::Color::from_str(
                &theme.schemes.light.surface_bright.as_hex().to_string(),
            )
            .unwrap(),
            surface_dim: iced::Color::from_str(
                &theme.schemes.light.surface_dim.as_hex().to_string(),
            )
            .unwrap(),
            scrim: iced::Color::from_str(&theme.schemes.light.scrim.as_hex().to_string()).unwrap(),
            shadow: iced::Color::from_str(&theme.schemes.light.shadow.as_hex().to_string())
                .unwrap(),
            outline: iced::Color::from_str(&theme.schemes.light.outline.as_hex().to_string())
                .unwrap(),
            outline_variant: iced::Color::from_str(
                &theme.schemes.light.outline_variant.as_hex().to_string(),
            )
            .unwrap(),
        },
        mode: iced_m3::theme::Mode::Light,
    };
    Ok(theme)
}
