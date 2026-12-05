use crate::platforms::platform::Platform;

use super::platform::AndroidPlatformState;
use std::{
    cell::RefCell,
    sync::Arc
};

pub(crate) struct PlatformContext;

thread_local! {
    static CONTEXT: RefCell<Option<Arc<AndroidPlatformState>>> =
        const { RefCell::new(None) };
}

impl PlatformContext {
    pub(crate) fn set(state: Arc<AndroidPlatformState>) {
        CONTEXT.with(|context| {
            *context.borrow_mut() = Some(state);
        });
    }

    pub(crate) fn get() -> Arc<AndroidPlatformState> {
        CONTEXT.with(|context| {
            context.borrow()
                .as_ref()
                .expect("Android platform not set")
                .clone()
        })
    }
}