//! Files of bytes under the extension bridge. The bridge's store
//! (`xetal_ext_bridge::ExtStore`) passes text on to the store it wraps
//! but not bytes: for those it falls back on a text store's behavior,
//! so `[]B_PUT` wrote marked hex text and `[]B_GET` refused a file that
//! is not UTF-8 (ask VE6, `docs/asks/X_eTaL-extensions.md`). This
//! wrapper sends bytes to the disk, as `xetal` does, and leaves
//! everything else to the store it holds. It goes when VE6 lands.

use xetal_store::{Disk, Part, Store};

/// The prefix of a path that names an extension function.
const EXT: &str = "ext:";

/// A store whose files of bytes are the disk's.
pub struct DiskBytes<S: Store>(pub S);

impl<S: Store> Store for DiskBytes<S> {
    fn get(&self, path: &str) -> Result<String, String> {
        self.0.get(path)
    }

    fn put(&self, path: &str, text: &str) -> Result<(), String> {
        self.0.put(path, text)
    }

    fn get_bytes(&self, path: &str, part: Option<(u64, u64)>) -> Result<Part, String> {
        if path.starts_with(EXT) {
            self.0.get_bytes(path, part)
        } else {
            Disk.get_bytes(path, part)
        }
    }

    fn put_bytes(&self, path: &str, bytes: &[u8]) -> Result<(), String> {
        if path.starts_with(EXT) {
            self.0.put_bytes(path, bytes)
        } else {
            Disk.put_bytes(path, bytes)
        }
    }

    fn line(&self) -> Result<String, String> {
        self.0.line()
    }

    fn show(&self, svg: &str) -> Result<(), String> {
        self.0.show(svg)
    }

    fn take_shown(&self) -> Vec<String> {
        self.0.take_shown()
    }
}
