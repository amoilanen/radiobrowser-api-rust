use crate::api::data::Station;
use serde::{Deserialize, Serialize};

/* Example from ticket:
https://gitlab.com/radiobrowser/radiobrowser-api-rust/-/issues?sort=created_date&state=opened&first_page_size=100&show=eyJpaWQiOiIyNDgiLCJmdWxsX3BhdGgiOiJyYWRpb2Jyb3dzZXIvcmFkaW9icm93c2VyLWFwaS1ydXN0IiwiaWQiOjE4MjUxNTIxMX0%3D

{
  "audio": {
    "hasPlaylist": true,
    "isRealtime": true,
    "streamUrl": "https://dispatcher.rndfnk.com/br/br3/live/mp3/mid",
    "streams": [
      {
        "hasPlaylist": true,
        "isRealtime": true,
        "streamUrl": "https://dispatcher.rndfnk.com/br/br3/live/mp3/mid"
      }
    ]
  },
  "name": "BAYERN 3",
  "streamType": "liveRadio"
}
 */

#[derive(PartialEq, Serialize, Deserialize, Debug)]
pub struct StationSoundTouch {
    pub name: String,
    #[serde(rename = "streamType")]
    pub stream_type: String,
    pub audio: StationSoundTouchAudio,
}

#[derive(PartialEq, Serialize, Deserialize, Debug)]
pub struct StationSoundTouchAudio {
    #[serde(rename = "hasPlaylist")]
    pub has_playlist: bool,
    #[serde(rename = "isRealtime")]
    pub is_realtime: bool,
    #[serde(rename = "streamUrl")]
    pub stream_url: String,
    pub streams: Vec<StationSoundTouchAudioStreams>,
}

#[derive(PartialEq, Serialize, Deserialize, Debug)]
pub struct StationSoundTouchAudioStreams {
    #[serde(rename = "hasPlaylist")]
    pub has_playlist: bool,
    #[serde(rename = "isRealtime")]
    pub is_realtime: bool,
    #[serde(rename = "streamUrl")]
    pub stream_url: String,
}

impl From<Station> for StationSoundTouch {
    fn from(value: Station) -> Self {
        StationSoundTouch {
            name: value.name,
            stream_type: "liveRadio".to_string(),
            audio: StationSoundTouchAudio {
                has_playlist: true,
                is_realtime: true,
                stream_url: value.url_resolved.clone(),
                streams: vec![StationSoundTouchAudioStreams {
                    has_playlist: true,
                    is_realtime: true,
                    stream_url: value.url_resolved,
                }],
            },
        }
    }
}
