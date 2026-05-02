// Copyright 2014-2021 The winit contributors
// Copyright 2021-2023 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0

use std::time::{Duration, Instant};

use chrono::Local;
#[cfg(target_os = "macos")]
use tao::{dpi::LogicalPosition, platform::macos::WindowBuilderExtMacOS};
use tao::{
  event::{Event, StartCause, WindowEvent},
  event_loop::{ControlFlow, EventLoop},
  window::WindowBuilder,
};

fn current_title() -> String {
  format!("Current date and time: {}", Local::now().format("%Y-%m-%d %H:%M:%S"))
}

#[allow(clippy::single_match)]
fn main() {
  env_logger::init();
  let event_loop = EventLoop::new();

  let window_builder = WindowBuilder::new().with_title(current_title());

  #[cfg(target_os = "macos")]
  let window_builder = window_builder.with_traffic_light_inset(LogicalPosition::new(96.0, 24.0));

  let window = window_builder.build(&event_loop).unwrap();

  let update_interval = Duration::from_secs(1);

  event_loop.run(move |event, _, control_flow| {
    match event {
      Event::NewEvents(StartCause::Init) => {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + update_interval);
      }
      Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
        window.set_title(&current_title());
        *control_flow = ControlFlow::WaitUntil(Instant::now() + update_interval);
      }
      Event::WindowEvent {
        event: WindowEvent::CloseRequested,
        ..
      } => *control_flow = ControlFlow::Exit,
      _ => (),
    }
  });
}
