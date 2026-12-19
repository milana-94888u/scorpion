use std::vec;

use little_exif::endian::Endian;
use little_exif::exif_tag::ExifTag;
use little_exif::exif_tag_format::{
    DOUBLE, FLOAT, INT8S, INT8U, INT16S, INT16U, INT32S, INT32U, RATIONAL64S, RATIONAL64U, STRING,
    UNDEF,
};
use little_exif::ifd::{ExifTagGroup, ImageFileDirectory};
use little_exif::metadata::Metadata;
use little_exif::rational::{iR64, uR64};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(remote = "Endian")]
enum EndianDef {
    Big,
    Little,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ExifTagGroup")]
enum ExifTagGroupDef {
    GENERIC,
    EXIF,
    INTEROP,
    GPS,
}

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize)]
#[serde(remote = "uR64")]
struct uR64Def {
    pub nominator: u32,
    pub denominator: u32,
}

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize)]
#[serde(remote = "iR64")]
struct iR64Def {
    pub nominator: i32,
    pub denominator: i32,
}

// so far vibecoded, couldn't figure out a better approach
mod rational64u_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

    use little_exif::rational::uR64;

    use super::uR64Def;

    pub fn serialize<S>(value: &Vec<uR64>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct RemoteRef<'a>(&'a uR64);

        impl Serialize for RemoteRef<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                uR64Def::serialize(self.0, serializer)
            }
        }

        let mut seq = serializer.serialize_seq(Some(value.len()))?;

        for item in value {
            seq.serialize_element(&RemoteRef(item))?;
        }

        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<uR64>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(transparent)]
        struct RemoteOwned(#[serde(with = "uR64Def")] uR64);

        let values = Vec::<RemoteOwned>::deserialize(deserializer)?;

        Ok(values.into_iter().map(|v| v.0).collect())
    }
}

mod rational64s_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

    use little_exif::rational::iR64;

    use super::iR64Def;

    pub fn serialize<S>(value: &Vec<iR64>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct RemoteRef<'a>(&'a iR64);

        impl Serialize for RemoteRef<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                iR64Def::serialize(self.0, serializer)
            }
        }

        let mut seq = serializer.serialize_seq(Some(value.len()))?;

        for item in value {
            seq.serialize_element(&RemoteRef(item))?;
        }

        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<iR64>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(transparent)]
        struct RemoteOwned(#[serde(with = "iR64Def")] iR64);

        let values = Vec::<RemoteOwned>::deserialize(deserializer)?;

        Ok(values.into_iter().map(|v| v.0).collect())
    }
}

// very dirty, but i want to avoid forking a crate
#[derive(Serialize, Deserialize)]
#[serde(remote = "ExifTag")]
enum ExifTagDef {
    GPSVersionID(INT8U),
    GPSLatitudeRef(STRING),
    GPSLatitude(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSLongitudeRef(STRING),
    GPSLongitude(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSAltitudeRef(INT8U),
    GPSAltitude(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSTimeStamp(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSSatellites(STRING),
    GPSStatus(STRING),
    GPSMeasureMode(STRING),
    GPSDOP(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSSpeedRef(STRING),
    GPSSpeed(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSTrackRef(STRING),
    GPSTrack(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSImgDirectionRef(STRING),
    GPSImgDirection(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSMapDatum(STRING),
    GPSDestLatitudeRef(STRING),
    GPSDestLatitude(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSDestLongitudeRef(STRING),
    GPSDestLongitude(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSDestBearingRef(STRING),
    GPSDestBearing(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSDestDistanceRef(STRING),
    GPSDestDistance(#[serde(with = "rational64u_vec")] RATIONAL64U),
    GPSProcessingMethod(UNDEF),
    GPSAreaInformation(UNDEF),
    GPSDateStamp(STRING),
    GPSDifferential(INT16U),
    GPSHPositioningError(#[serde(with = "rational64u_vec")] RATIONAL64U),
    InteroperabilityIndex(STRING),
    InteroperabilityVersion(UNDEF),
    ImageWidth(INT32U),
    ImageHeight(INT32U),
    BitsPerSample(INT16U),
    Compression(INT16U),
    PhotometricInterpretation(INT16U),
    CellWidth(INT16U),
    CellHeight(INT16U),
    ImageDescription(STRING),
    Make(STRING),
    Model(STRING),
    Orientation(INT16U),
    SamplesPerPixel(INT16U),
    RowsPerStrip(INT32U),
    XResolution(#[serde(with = "rational64u_vec")] RATIONAL64U),
    YResolution(#[serde(with = "rational64u_vec")] RATIONAL64U),
    PlanarConfiguration(INT16U),
    ResolutionUnit(INT16U),
    TransferFunction(INT16U),
    Software(STRING),
    ModifyDate(STRING),
    Artist(STRING),
    WhitePoint(#[serde(with = "rational64u_vec")] RATIONAL64U),
    PrimaryChromaticities(#[serde(with = "rational64u_vec")] RATIONAL64U),
    ColorMap(INT16U),
    YCbCrCoefficients(#[serde(with = "rational64u_vec")] RATIONAL64U),
    YCbCrSubSampling(INT16U),
    YCbCrPositioning(INT16U),
    ReferenceBlackWhite(#[serde(with = "rational64u_vec")] RATIONAL64U),
    Copyright(STRING),
    ExposureTime(#[serde(with = "rational64u_vec")] RATIONAL64U),
    FNumber(#[serde(with = "rational64u_vec")] RATIONAL64U),
    ExifOffset(INT32U),
    ExposureProgram(INT16U),
    SpectralSensitivity(STRING),
    GPSInfo(INT32U),
    ISO(INT16U),
    OECF(UNDEF),
    SensitivityType(INT16U),
    StandardOutputSensitivity(INT32U),
    RecommendedExposureIndex(INT32U),
    ISOSpeed(INT32U),
    ISOSpeedLatitudeyyy(INT32U),
    ISOSpeedLatitudezzz(INT32U),
    ExifVersion(UNDEF),
    DateTimeOriginal(STRING),
    CreateDate(STRING),
    OffsetTime(STRING),
    OffsetTimeOriginal(STRING),
    OffsetTimeDigitized(STRING),
    ComponentsConfiguration(UNDEF),
    CompressedBitsPerPixel(#[serde(with = "rational64u_vec")] RATIONAL64U),
    ShutterSpeedValue(#[serde(with = "rational64s_vec")] RATIONAL64S),
    ApertureValue(#[serde(with = "rational64u_vec")] RATIONAL64U),
    BrightnessValue(#[serde(with = "rational64s_vec")] RATIONAL64S),
    ExposureCompensation(#[serde(with = "rational64s_vec")] RATIONAL64S),
    MaxApertureValue(#[serde(with = "rational64u_vec")] RATIONAL64U),
    SubjectDistance(#[serde(with = "rational64u_vec")] RATIONAL64U),
    MeteringMode(INT16U),
    LightSource(INT16U),
    Flash(INT16U),
    FocalLength(#[serde(with = "rational64u_vec")] RATIONAL64U),
    SubjectArea(INT16U),
    MakerNote(UNDEF),
    UserComment(UNDEF),
    SubSecTime(STRING),
    SubSecTimeOriginal(STRING),
    SubSecTimeDigitized(STRING),
    AmbientTemperature(#[serde(with = "rational64s_vec")] RATIONAL64S),
    Humidity(#[serde(with = "rational64u_vec")] RATIONAL64U),
    Pressure(#[serde(with = "rational64u_vec")] RATIONAL64U),
    WaterDepth(#[serde(with = "rational64s_vec")] RATIONAL64S),
    Acceleration(#[serde(with = "rational64u_vec")] RATIONAL64U),
    CameraElevationAngle(#[serde(with = "rational64s_vec")] RATIONAL64S),
    FlashpixVersion(UNDEF),
    ColorSpace(INT16U),
    ExifImageWidth(INT32U),
    ExifImageHeight(INT32U),
    RelatedSoundFile(STRING),
    InteropOffset(INT32U),
    FlashEnergy(#[serde(with = "rational64u_vec")] RATIONAL64U),
    SpatialFrequencyResponse(INT16U),
    FocalPlaneXResolution(#[serde(with = "rational64u_vec")] RATIONAL64U),
    FocalPlaneYResolution(#[serde(with = "rational64u_vec")] RATIONAL64U),
    FocalPlaneResolutionUnit(INT16U),
    SubjectLocation(INT16U),
    ExposureIndex(#[serde(with = "rational64u_vec")] RATIONAL64U),
    SensingMethod(INT16U),
    FileSource(UNDEF),
    SceneType(UNDEF),
    CFAPattern(UNDEF),
    CustomRendered(INT16U),
    ExposureMode(INT16U),
    WhiteBalance(INT16U),
    DigitalZoomRatio(#[serde(with = "rational64u_vec")] RATIONAL64U),
    FocalLengthIn35mmFormat(INT16U),
    SceneCaptureType(INT16U),
    GainControl(INT16U),
    Contrast(INT16U),
    Saturation(INT16U),
    Sharpness(INT16U),
    DeviceSettingDescription(UNDEF),
    SubjectDistanceRange(INT16U),
    ImageUniqueID(STRING),
    OwnerName(STRING),
    SerialNumber(STRING),
    LensInfo(#[serde(with = "rational64u_vec")] RATIONAL64U),
    LensMake(STRING),
    LensModel(STRING),
    LensSerialNumber(STRING),
    CompositeImage(INT16U),
    CompositeImageCount(INT16U),
    CompositeImageExposureTimes(UNDEF),
    Gamma(#[serde(with = "rational64u_vec")] RATIONAL64U),
    StripOffsets(Vec<u32>, Vec<Vec<u8>>),
    StripByteCounts(Vec<u32>),
    ThumbnailOffset(Vec<u32>, Vec<u8>),
    ThumbnailLength(Vec<u32>),
    UnknownINT8U(INT8U, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownSTRING(STRING, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownINT16U(INT16U, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownINT32U(INT32U, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownRATIONAL64U(
        #[serde(with = "rational64u_vec")] RATIONAL64U,
        u16,
        #[serde(with = "ExifTagGroupDef")] ExifTagGroup,
    ),
    UnknownINT8S(INT8S, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownUNDEF(UNDEF, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownINT16S(INT16S, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownINT32S(INT32S, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownRATIONAL64S(
        #[serde(with = "rational64s_vec")] RATIONAL64S,
        u16,
        #[serde(with = "ExifTagGroupDef")] ExifTagGroup,
    ),
    UnknownFLOAT(FLOAT, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
    UnknownDOUBLE(DOUBLE, u16, #[serde(with = "ExifTagGroupDef")] ExifTagGroup),
}

mod exiftag_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

    use little_exif::exif_tag::ExifTag;

    use super::ExifTagDef;

    pub fn serialize<S>(value: &Vec<ExifTag>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct RemoteRef<'a>(&'a ExifTag);

        impl Serialize for RemoteRef<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                ExifTagDef::serialize(self.0, serializer)
            }
        }

        let mut seq = serializer.serialize_seq(Some(value.len()))?;

        for item in value {
            seq.serialize_element(&RemoteRef(item))?;
        }

        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<ExifTag>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(transparent)]
        struct RemoteOwned(#[serde(with = "ExifTagDef")] ExifTag);

        let values = Vec::<RemoteOwned>::deserialize(deserializer)?;

        Ok(values.into_iter().map(|v| v.0).collect())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "ImageFileDirectory")]
struct ImageFileDirectoryDef {
    #[serde(getter = "ImageFileDirectory::get_tags")]
    #[serde(with = "exiftag_vec")]
    tags: Vec<ExifTag>,
    #[serde(getter = "ImageFileDirectory::get_ifd_type")]
    #[serde(with = "ExifTagGroupDef")]
    ifd_type: ExifTagGroup,
    #[serde(getter = "ImageFileDirectory::get_generic_ifd_nr")]
    generic_ifd_nr: u32,
}

impl From<ImageFileDirectoryDef> for ImageFileDirectory {
    fn from(value: ImageFileDirectoryDef) -> Self {
        ImageFileDirectory::new_with_tags(value.tags, value.ifd_type, value.generic_ifd_nr)
    }
}

mod ifd_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

    use little_exif::ifd::ImageFileDirectory;

    use super::ImageFileDirectoryDef;

    pub fn serialize<S>(value: &Vec<ImageFileDirectory>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct RemoteRef<'a>(&'a ImageFileDirectory);

        impl Serialize for RemoteRef<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                ImageFileDirectoryDef::serialize(self.0, serializer)
            }
        }

        let mut seq = serializer.serialize_seq(Some(value.len()))?;

        for item in value {
            seq.serialize_element(&RemoteRef(item))?;
        }

        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<ImageFileDirectory>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(transparent)]
        struct RemoteOwned(#[serde(with = "ImageFileDirectoryDef")] ImageFileDirectory);

        let values = Vec::<RemoteOwned>::deserialize(deserializer)?;

        Ok(values.into_iter().map(|v| v.0).collect())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Metadata")]
struct MetadataDef {
    #[serde(getter = "Metadata::get_endian")]
    #[serde(with = "EndianDef")]
    endian: Endian,
    #[serde(getter = "Metadata::get_ifds")]
    #[serde(with = "ifd_vec")]
    image_file_directories: Vec<ImageFileDirectory>,
}

// very dirty, idk
struct MetadataHack {
    endian: Endian,
    image_file_directories: Vec<ImageFileDirectory>,
}

impl From<MetadataDef> for Metadata {
    fn from(value: MetadataDef) -> Self {
        let hack = MetadataHack {
            endian: value.endian,
            image_file_directories: value.image_file_directories,
        };
        unsafe { std::mem::transmute(hack) }
    }
}

#[tauri::command]
fn retreive_metadata(path: &str) -> String {
    let mut is_new = false;
    let image_path = std::path::Path::new(path);
    let metadata = match Metadata::new_from_path(&image_path) {
        Ok(v) => v,
        Err(e) if e.to_string() == "No EXIF data found!" => {
            is_new = true;
            Metadata::new()
        }
        Err(_) => return "ERROR,{}".to_string(),
    };
    let mut output = vec![];
    let mut serializer = serde_json::Serializer::new(&mut output);
    MetadataDef::serialize(&metadata, &mut serializer).unwrap();
    (if is_new {
        "EMPTY,".to_string()
    } else {
        "OK,".to_string()
    }) + &String::from_utf8_lossy_owned(output)
}

#[tauri::command]
fn save_metadata(path: &str, md: &str) -> String {
    println!("raw md: {:?}", md);
    let image_path = std::path::Path::new(path);
    let mut deserializer = serde_json::Deserializer::from_str(md);
    let metadata = match MetadataDef::deserialize(&mut deserializer) {
        Ok(metadata) => metadata,
        Err(_) => return "ERROR".to_string(),
    };
    println!("{:?}", metadata);
    match metadata.write_to_file(image_path) {
        Ok(_) => "OK".to_string(),
        Err(_) => "ERROR".to_string(),
    }
}

// the old experiments command
// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(p: &str) -> String {
    let image_path = std::path::Path::new(p);
    let mut metadata = match Metadata::new_from_path(&image_path) {
        Ok(v) => v,
        Err(e) if e.to_string() == "No EXIF data found!" => Metadata::new(),
        Err(_) => return "".to_string(),
    };
    let mut output = vec![];
    let mut serializer = serde_json::Serializer::new(&mut output);
    MetadataDef::serialize(&metadata, &mut serializer).unwrap();
    let md = String::from_utf8_lossy_owned(output);
    println!("Serialized: {} ", md);
    println!("{:?}", metadata);
    let mut deserializer = serde_json::Deserializer::from_str(md.as_str());
    println!("{:?}", MetadataDef::deserialize(&mut deserializer));

    format!("Hello, {:?}! You've been greeted from Rust!", metadata)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![retreive_metadata, save_metadata])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
