#![allow(unused_imports)]
#![allow(unused_macros)]
pub use log::{debug, error, info, trace, warn};
pub use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex},
};
macro_rules! lines {
    ($($s:literal),* $(,)?) => {
        concat!($($s, "\n"),*)
    };
}
pub(crate) use lines;
