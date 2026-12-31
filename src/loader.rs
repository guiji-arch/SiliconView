use crate::photo::{self, Result};
use eframe::egui::Context;
use image::RgbaImage;
use std::{
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

pub struct Job {
    pub id: u64,
    pub paths: Vec<PathBuf>,
    pub index: usize,
    pub scan: bool,
}
pub struct Loaded {
    pub job: Job,
    pub photo: Result<Arc<RgbaImage>>,
}
pub struct Loader {
    pub tx: mpsc::Sender<Job>,
    pub rx: mpsc::Receiver<Loaded>,
}
fn signature(p: &Path) -> Option<(u64, std::time::SystemTime)> {
    let meta = p.metadata().ok()?;
    Some((meta.len(), meta.modified().ok()?))
}
fn resolve(job: &mut Job) -> Result<()> {
    if job.scan {
        let first = &job.paths[0];
        let dir = first.is_dir();
        let parent = if dir {
            first.as_path()
        } else {
            first.parent().unwrap_or(Path::new("."))
        };
        match photo::folder(parent) {
            Ok(list) if dir => {
                if list.is_empty() {
                    return Err("目录中没有可浏览的图片".into());
                }
                job.paths = list;
            }
            Ok(list) => {
                if let Some(idx) = list.iter().position(|p| {
                    p == first || p.as_os_str().eq_ignore_ascii_case(first.as_os_str())
                }) {
                    job.index = idx;
                    job.paths = list;
                }
            }
            Err(err) if dir => return Err(err),
            _ => (),
        }
    }
    Ok(())
}
impl Loader {
    pub fn start(ctx: Context) -> Self {
        let (tx, requests) = mpsc::channel::<Job>();
        let (results, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut cached = None;
            let mut pending = None;
            while let Some(mut job) = pending.take().or_else(|| requests.recv().ok()) {
                while let Ok(newer) = requests.try_recv() {
                    job = newer
                }
                let photo = resolve(&mut job).and_then(|_| {
                    let path = &job.paths[job.index];
                    if let Some((old, key, im)) = cached.take() {
                        if *path == old && signature(path) == Some(key) {
                            return Ok(im);
                        }
                    }
                    photo::decode(path).map(Arc::new)
                });
                let next = if job.paths.len() > 1 && photo.is_ok() {
                    Some(job.paths[(job.index + 1) % job.paths.len()].clone())
                } else {
                    None
                };
                if results.send(Loaded { job, photo }).is_err() {
                    break;
                }
                ctx.request_repaint();
                if let Some(path) = next {
                    if let Ok(new) = requests.recv_timeout(Duration::from_millis(250)) {
                        pending = Some(new);
                        continue;
                    }
                    if path.to_string_lossy().starts_with(r"\\") {
                        continue;
                    }
                    if let Some(key) = signature(&path).filter(|s| s.0 < 12_000_000) {
                        if image::image_dimensions(&path)
                            .is_ok_and(|(w, h)| w as u64 * h as u64 <= 16_000_000)
                        {
                            if let Ok(im) = photo::decode(&path) {
                                cached = Some((path, key, Arc::new(im)))
                            }
                        }
                    }
                }
            }
        });
        Self { tx, rx }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folder_and_single_file() {
        let temp = tempfile::tempdir().unwrap();
        let mut job = Job {
            id: 1,
            paths: vec![temp.path().to_owned()],
            index: 0,
            scan: true,
        };
        assert!(resolve(&mut job).is_err());
        let selected = temp.path().join("楼梯 10.jpg");
        for name in ["楼梯 10.jpg", "楼梯 2.jpg", "备注.txt"] {
            std::fs::write(temp.path().join(name), []).unwrap();
        }
        job.paths = vec![selected.clone()];
        resolve(&mut job).unwrap();
        assert_eq!(job.paths.len(), 2);
        assert_eq!(job.index, 1);
        assert_eq!(job.paths[job.index], selected);
        assert!(photo::decode(&selected).is_err());
    }
    #[test]
    fn installer_lists_every_supported_extension() {
        let script = include_str!("../installer/SiliconView.nsi");
        let formats: Vec<_> = script
            .lines()
            .filter_map(|line| line.trim().strip_prefix("!insertmacro ${ACTION} "))
            .collect();
        assert_eq!(formats.len(), photo::TYPES.len());
        assert!(photo::TYPES.iter().all(|ext| formats.contains(ext)));
        assert!(!script.contains("UserChoice"));
    }
}
