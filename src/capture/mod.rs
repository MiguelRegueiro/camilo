mod camera_modes;
mod camera_stream;
mod ffmpeg;
#[cfg(target_os = "freebsd")]
mod freebsd_v4l2;
mod latest_capture_thumbnail;
#[cfg(not(target_os = "freebsd"))]
mod linux_v4l2;
mod media_path;
mod photo_capture;
mod rgb_frame;
mod video_recording;

pub(crate) use camera_modes::apply_best_camera_mode;
pub(crate) use camera_stream::{CameraFrameStatus, CameraStream};
pub(crate) use latest_capture_thumbnail::{
    CaptureThumbnail, THUMBNAIL_SIZE, capture_image_paths, latest_capture_thumbnail,
    latest_image_path, load_gallery_image, square_thumbnail,
};
pub(crate) use media_path::gallery_photo_date;
pub(crate) use photo_capture::save_capture;
pub(crate) use rgb_frame::{Rgb24Scaler, frame_len};
pub(crate) use video_recording::{VideoRecording, audio_input_available};
