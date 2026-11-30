use super::types::*;

#[repr(C)]
pub struct ANativeActivityCallback {
    pub on_start: ActivityCallback,
    pub on_resume: ActivityCallback,
    pub on_save_instance_state: SaveStateCallback,
    pub on_pause: ActivityCallback,
    pub on_stop: ActivityCallback,
    pub on_destroy: ActivityCallback,

    pub on_window_focus_changed: FocusCallback,

    pub on_native_window_created: WindowCallback,
    pub on_native_window_resized: WindowCallback,
    pub on_native_window_redraw_needed: WindowCallback,
    pub on_native_window_destroyed: WindowCallback,

    pub on_input_queue_created: InputQueueCallback,
    pub on_input_queue_destroyed: InputQueueCallback,

    pub on_content_rect_changed: ContentRectCallback,
    pub on_configuration_changed: ActivityCallback,
    pub on_low_memory: ActivityCallback
}