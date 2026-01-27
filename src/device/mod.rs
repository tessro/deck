mod render;

pub use render::*;

use anyhow::{anyhow, Result};
use elgato_streamdeck::{info::Kind, StreamDeck, StreamDeckInput};
use hidapi::HidApi;

pub struct Device {
    deck: StreamDeck,
    kind: Kind,
}

impl Device {
    pub fn connect(serial: Option<&str>) -> Result<Self> {
        let hid = HidApi::new()?;

        let (kind, device_serial) = if let Some(s) = serial {
            let kind = elgato_streamdeck::list_devices(&hid)
                .into_iter()
                .find(|(_, ser)| ser == s)
                .map(|(k, _)| k)
                .ok_or_else(|| anyhow!("Device with serial {} not found", s))?;
            (kind, s.to_string())
        } else {
            elgato_streamdeck::list_devices(&hid)
                .into_iter()
                .next()
                .ok_or_else(|| anyhow!("No Stream Deck devices found"))?
        };

        let deck = StreamDeck::connect(&hid, kind, &device_serial)?;

        Ok(Self { deck, kind })
    }

    pub fn key_count(&self) -> u8 {
        self.kind.key_count()
    }

    pub fn key_columns(&self) -> u8 {
        self.kind.column_count()
    }

    pub fn key_rows(&self) -> u8 {
        self.kind.row_count()
    }

    pub fn image_size(&self) -> (usize, usize) {
        let (w, h) = self.kind.key_image_format().size;
        (w, h)
    }

    pub fn set_brightness(&mut self, brightness: u8) -> Result<()> {
        self.deck.set_brightness(brightness)?;
        Ok(())
    }

    pub fn clear_all(&mut self) -> Result<()> {
        self.deck.reset()?;
        Ok(())
    }

    pub fn set_button_image(&mut self, key: u8, image_data: &[u8]) -> Result<()> {
        let img = image::load_from_memory(image_data)?;
        self.deck.set_button_image(key, img)?;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<()> {
        self.deck.flush()?;
        Ok(())
    }

    pub fn read_buttons(&mut self, timeout: Option<std::time::Duration>) -> Result<Vec<u8>> {
        match self.deck.read_input(timeout)? {
            StreamDeckInput::ButtonStateChange(states) => {
                Ok(states
                    .iter()
                    .enumerate()
                    .filter(|(_, pressed)| **pressed)
                    .map(|(i, _)| i as u8)
                    .collect())
            }
            _ => Ok(vec![]),
        }
    }
}

pub fn list_devices() -> Result<Vec<DeviceInfo>> {
    let hid = HidApi::new()?;
    let devices: Vec<DeviceInfo> = elgato_streamdeck::list_devices(&hid)
        .into_iter()
        .map(|(kind, serial)| DeviceInfo {
            kind: format!("{:?}", kind),
            serial,
            key_count: kind.key_count(),
            key_columns: kind.column_count(),
            key_rows: kind.row_count(),
        })
        .collect();
    Ok(devices)
}

#[derive(Debug)]
pub struct DeviceInfo {
    pub kind: String,
    pub serial: String,
    pub key_count: u8,
    pub key_columns: u8,
    pub key_rows: u8,
}
