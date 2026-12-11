//! Forward tracking of detected objects across time frames.
//!
//! Matching is greedy and global per frame pair: all track-to-object distances
//! are sorted, and the shortest pairs are assigned first. A track keeps its ID
//! for its whole life. Tracks never match backwards.

use crate::Blob;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrackPoint {
    pub frame: usize,
    pub x: f32,
    pub y: f32,
    pub area: f32,
    pub d_eq: f32,
    pub mean_intensity: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: usize,
    pub points: Vec<TrackPoint>,
    /// Distance from the first to the last point, in pixels.
    pub displacement: f32,
    /// Sum of the step lengths, in pixels.
    pub path_length: f32,
    /// Path length per time, in µm per second.
    pub speed_um_per_s: f32,
    pub area_change_percent: f32,
}

/// Track objects over `frames`.
///
/// `max_shift_px` is the largest allowed distance between two frames. A larger
/// jump starts a new track. Empty frames end nothing and cause no panic.
pub fn track(
    frames: &[Vec<Blob>],
    max_shift_px: f32,
    frame_interval_s: f32,
    um_per_px: f32,
) -> Vec<Track> {
    let max_shift = if max_shift_px.is_finite() {
        max_shift_px.max(0.0)
    } else {
        0.0
    };
    let interval = if frame_interval_s.is_finite() && frame_interval_s > 0.0 {
        frame_interval_s
    } else {
        0.0
    };
    let scale = if um_per_px.is_finite() && um_per_px > 0.0 {
        um_per_px
    } else {
        0.0
    };

    let mut tracks: Vec<Track> = Vec::new();
    let mut active: Vec<usize> = Vec::new();
    let mut next_id = 1usize;

    for (frame_index, blobs) in frames.iter().enumerate() {
        if blobs.is_empty() {
            // Keep active tracks across an empty frame; they may reappear.
            continue;
        }

        if active.is_empty() {
            for blob in blobs {
                active.push(add_track(&mut tracks, next_id, frame_index, blob));
                next_id += 1;
            }
            continue;
        }

        let mut assignments: Vec<(f32, usize, usize)> = Vec::new();
        for (track_slot, track_index) in active.iter().enumerate() {
            let Some(last) = tracks[*track_index].points.last() else {
                continue;
            };
            for (blob_index, blob) in blobs.iter().enumerate() {
                let dx = blob.cx - last.x;
                let dy = blob.cy - last.y;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance.is_finite() && distance <= max_shift {
                    assignments.push((distance, track_slot, blob_index));
                }
            }
        }
        assignments.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut track_used = vec![false; active.len()];
        let mut blob_used = vec![false; blobs.len()];
        let mut next_active = Vec::new();
        for (_, track_slot, blob_index) in assignments {
            if track_used[track_slot] || blob_used[blob_index] {
                continue;
            }
            track_used[track_slot] = true;
            blob_used[blob_index] = true;
            let track_index = active[track_slot];
            push_point(&mut tracks[track_index], frame_index, &blobs[blob_index]);
            next_active.push(track_index);
        }

        for (blob_index, blob) in blobs.iter().enumerate() {
            if blob_used[blob_index] {
                continue;
            }
            next_active.push(add_track(&mut tracks, next_id, frame_index, blob));
            next_id += 1;
        }
        active = next_active;
    }

    for track in &mut tracks {
        finalize(track, interval, scale);
    }
    tracks
}

fn add_track(tracks: &mut Vec<Track>, id: usize, frame: usize, blob: &Blob) -> usize {
    let mut track = Track {
        id,
        ..Default::default()
    };
    push_point(&mut track, frame, blob);
    tracks.push(track);
    tracks.len() - 1
}

fn push_point(track: &mut Track, frame: usize, blob: &Blob) {
    track.points.push(TrackPoint {
        frame,
        x: blob.cx,
        y: blob.cy,
        area: blob.area,
        d_eq: blob.d_eq,
        mean_intensity: blob.mean_intensity,
    });
}

fn finalize(track: &mut Track, interval: f32, scale: f32) {
    let Some(first) = track.points.first() else {
        return;
    };
    let Some(last) = track.points.last() else {
        return;
    };
    let dx = last.x - first.x;
    let dy = last.y - first.y;
    track.displacement = (dx * dx + dy * dy).sqrt();

    let mut path = 0.0f64;
    for pair in track.points.windows(2) {
        let dx = pair[1].x - pair[0].x;
        let dy = pair[1].y - pair[0].y;
        path += ((dx * dx + dy * dy) as f64).sqrt();
    }
    track.path_length = path as f32;

    let elapsed_frames = last.frame.saturating_sub(first.frame);
    let elapsed = elapsed_frames as f32 * interval;
    track.speed_um_per_s = if elapsed > 0.0 && scale > 0.0 {
        track.path_length * scale / elapsed
    } else {
        0.0
    };

    track.area_change_percent = if first.area > 0.0 {
        (last.area - first.area) / first.area * 100.0
    } else {
        0.0
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(id: usize, cx: f32, cy: f32, area: f32) -> Blob {
        Blob {
            id,
            cx,
            cy,
            area,
            d_eq: 2.0 * (area / std::f32::consts::PI).sqrt(),
            feret_min: 2.0 * (area / std::f32::consts::PI).sqrt(),
            feret_max: 2.0 * (area / std::f32::consts::PI).sqrt(),
            perimeter: 2.0 * std::f32::consts::PI * (area / std::f32::consts::PI).sqrt(),
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 100.0,
            max_intensity: 120.0,
            integrated_intensity: area * 100.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    #[test]
    fn one_moving_object_keeps_its_track() {
        let frames = vec![
            vec![blob(1, 10.0, 20.0, 100.0)],
            vec![blob(1, 15.0, 20.0, 100.0)],
            vec![blob(1, 20.0, 20.0, 100.0)],
        ];
        let tracks = track(&frames, 10.0, 1.0, 0.5);
        assert_eq!(tracks.len(), 1);
        let track = &tracks[0];
        assert_eq!(track.points.len(), 3);
        assert_eq!(track.id, 1);
        assert!((track.displacement - 10.0).abs() < 1e-4);
        assert!((track.path_length - 10.0).abs() < 1e-4);
        assert!((track.speed_um_per_s - 2.5).abs() < 1e-4);
        assert_eq!(track.points[0].frame, 0);
        assert_eq!(track.points[2].frame, 2);
    }

    #[test]
    fn two_parallel_objects_do_not_swap() {
        let frames = vec![
            vec![blob(1, 10.0, 10.0, 100.0), blob(2, 30.0, 10.0, 100.0)],
            vec![blob(1, 12.0, 10.0, 100.0), blob(2, 32.0, 10.0, 100.0)],
            vec![blob(1, 14.0, 10.0, 100.0), blob(2, 34.0, 10.0, 100.0)],
        ];
        let tracks = track(&frames, 5.0, 1.0, 1.0);
        assert_eq!(tracks.len(), 2);
        let first = tracks.iter().find(|track| track.id == 1).expect("track 1");
        let second = tracks.iter().find(|track| track.id == 2).expect("track 2");
        assert_eq!(first.points.len(), 3);
        assert_eq!(second.points.len(), 3);
        assert!((first.points[2].x - 14.0).abs() < 1e-4);
        assert!((second.points[2].x - 34.0).abs() < 1e-4);
    }

    #[test]
    fn a_jump_larger_than_max_shift_starts_a_new_track() {
        let frames = vec![
            vec![blob(1, 10.0, 10.0, 100.0)],
            vec![blob(1, 50.0, 10.0, 100.0)],
        ];
        let tracks = track(&frames, 5.0, 1.0, 1.0);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].points.len(), 1);
        assert_eq!(tracks[1].points.len(), 1);
        assert_ne!(tracks[0].id, tracks[1].id);
    }

    #[test]
    fn empty_frames_are_safe() {
        assert!(track(&[], 10.0, 1.0, 1.0).is_empty());
        let frames = vec![
            Vec::new(),
            vec![blob(1, 10.0, 10.0, 100.0)],
            Vec::new(),
            vec![blob(1, 12.0, 10.0, 100.0)],
        ];
        let tracks = track(&frames, 5.0, 1.0, 0.5);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].points.len(), 2);
        assert_eq!(tracks[0].points[0].frame, 1);
        assert_eq!(tracks[0].points[1].frame, 3);
        // Two frames apart at 0.5 µm/px and 1 s per frame.
        assert!((tracks[0].speed_um_per_s - 0.5).abs() < 1e-4);
    }

    #[test]
    fn area_change_is_reported() {
        let frames = vec![
            vec![blob(1, 10.0, 10.0, 100.0)],
            vec![blob(1, 10.0, 10.0, 150.0)],
        ];
        let tracks = track(&frames, 1.0, 1.0, 1.0);
        assert!((tracks[0].area_change_percent - 50.0).abs() < 1e-4);
    }

    #[test]
    fn zero_or_invalid_time_gives_zero_speed() {
        let frames = vec![
            vec![blob(1, 10.0, 10.0, 100.0)],
            vec![blob(1, 12.0, 10.0, 100.0)],
        ];
        let tracks = track(&frames, 5.0, 0.0, 0.5);
        assert_eq!(tracks[0].speed_um_per_s, 0.0);
        let tracks = track(&frames, 5.0, f32::NAN, 0.5);
        assert_eq!(tracks[0].speed_um_per_s, 0.0);
    }
}
