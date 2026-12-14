//! Files attached to what you say, kept beside the log in a [`Store`](crate::store::Store)
//! (`files/<hash>`), so what you said names one by its hash for ever. Each is streamed to a file
//! of its own while hashed, up to the largest taken, then named by its hash; the same bytes
//! uploaded twice are one file.

use crate::store::Store;
use pico_protocol::FileHash;

pub type Files = Store<FileHash>;
