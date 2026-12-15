use std::collections::BTreeMap;

use anyhow::{Context, anyhow};
use derive_more::{AsMut, AsRef, Into, IntoIterator};
use serde::Serialize;

use crate::{
    errors::MpdError,
    from_mpd::{FromMpd, LineHandled, ParseErrorExt},
};

#[derive(Debug, Serialize, Default, IntoIterator, AsRef, AsMut, Into)]
pub struct Outputs(pub Vec<Output>);

#[derive(Debug, Default, Serialize)]
pub struct Output {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    pub plugin: String,
    /// The output's runtime attributes (`attribute: name=value`), e.g.
    /// `dop` of the ALSA output.
    pub attributes: BTreeMap<String, String>,
}

impl FromMpd for Outputs {
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
        if key == "outputid" {
            self.0.push(Output::default());
        }

        self.0
            .last_mut()
            .context(anyhow!(
                "No element in accumulator while parsing Outputs. Key '{key}' Value :'{value}'"
            ))?
            .next_internal(key, value)
    }
}

impl FromMpd for Output {
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
        match key {
            "outputid" => self.id = value.parse().logerr(key, &value)?,
            "outputname" => self.name = value,
            "outputenabled" => match value.as_str() {
                "0" => self.enabled = false,
                "1" => self.enabled = true,
                _ => return Ok(LineHandled::No { value }),
            },
            "plugin" => self.plugin = value,
            "attribute" => match value.split_once('=') {
                Some((name, attribute)) => {
                    self.attributes.insert(name.to_owned(), attribute.to_owned());
                }
                None => return Ok(LineHandled::No { value }),
            },
            _ => return Ok(LineHandled::No { value }),
        }
        Ok(LineHandled::Yes)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::Outputs;
    use crate::from_mpd::FromMpd;

    #[test]
    fn attributes_are_parsed() {
        let mut outputs = Outputs::default();
        for line in [
            "outputid: 0",
            "outputname: ALSA",
            "plugin: alsa",
            "outputenabled: 1",
            "attribute: allowed_formats=",
            "attribute: dop=0",
            "outputid: 1",
            "outputname: Rooms",
            "plugin: snapcast",
            "outputenabled: 0",
            "attribute: stream_uri=snapcast-tcp://<MPD>:1704/?stream=a=b",
        ] {
            outputs.next(line.to_owned()).unwrap();
        }

        let [alsa, rooms] = outputs.0.as_slice() else { panic!("two outputs expected") };
        assert_eq!(alsa.attributes.len(), 2);
        assert_eq!(alsa.attributes["allowed_formats"], "");
        assert_eq!(alsa.attributes["dop"], "0");
        assert!(!rooms.enabled);
        assert_eq!(rooms.attributes["stream_uri"], "snapcast-tcp://<MPD>:1704/?stream=a=b");
    }
}
