// Base code taken from https://github.com/twistedfall/opencv-rust/blob/master/examples/video_capture.rs
// By twistedfall
use opencv::prelude::*;
use opencv::{Result, highgui, videoio, imgproc, core};
use std::thread::current;
use std::vec;
use rotary_switch_helper::{
    PiInput, 
    SwitchDefinition, 
    RotaryDefinition,
    rotary_encoder::Direction
};

use crate::menu::MenuItem;

mod menu;
mod camera;


fn main() -> Result<()> {

	let encoder_up: bool = false;
	let encoder_down: bool = false;
	let switch: bool = false;

	//Taken from github.com/FLimburg/rotary-switch-helper/blob/main/README.md
	fn handle_rotation(name: &str, direction: Direction) {
		match direction {
			Direction::Clockwise => encoder_up = true,
			Direction::CounterClockwise => encoder_down = false,
			Direction::None => {}
			}
		}

	fn handle_switch(name: &str, pressed: bool) {
		if pressed {
			switch = true;
		} else {
			switch = false;
			}
		}

	let rotary_encoder = RotaryDefinition {
		name: "main_encoder".to_string(),
		name_shifted: None,
		dt_pin: 25,
		clk_pin: 23,
		sw_pin: None,
		callback: handle_rotation
	};

	let encoder_switch = SwitchDefinition {
		name: "button".to_string(),
		name_long_press: none,
		sw_pin: 24,
		time_threshold: None,
		callback: handle_switch
	};

	let color_map_names: Vec<&str> = vec![
		"Autumn", 
		"Bone",
		"Jet",
		"Winter",
		"Rainbow",
		"Ocean",
		"Summer",
		"Spring",
		"Cool",
		"HSV",
		"Pink",
		"Hot",
		"Parula",
		"Magma",
		"Inferno",
		"Plasma",
		"Viridis",
		"Cividis",
		"Twilight",
		"Twilight Shifted",
		"Turbo",
		"Deep green"
		]; // Reverse references for each of the color pallets

	let mode_names : Vec<&str> = vec![
		"Raw output",
		"Outline mode",
		"Threshold mode",
		"Adaptive Threshold"
	];

	let mut pallets_in_use: Vec<usize> = vec![1, 2, 4, 5, 11, 13, 21];

	// Window and camera initialisation
	let window = "video capture";
	highgui::named_window(window, highgui::WINDOW_GUI_NORMAL)?;
    highgui::set_window_property(window, highgui::WND_PROP_FULLSCREEN, 1.0);
	let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)?; // 0 is the default camera
	let opened = videoio::VideoCapture::is_opened(&cam)?;
	if !opened {
		panic!("Unable to open default camera!");
	}

	let mut current_menu_index: usize = 0;
	let mut show_menu: bool = false;
	let mut item_selected: bool = false;

	let menu_vec: Vec<MenuItem> = vec![
		menu::MenuItem::new_usize("pallet".to_string(), "Pallet".to_string(), menu::MenuTypes::MENU_USIZE, 0, pallets_in_use.len(), 0, pallets_in_use.len()),
		menu::MenuItem::new_usize("mode".to_string(), "Rendering mode".to_string(), menu::MenuTypes::MENU_USIZE, 0, 4, 0, 4)
	];



	// -------------- Main Loop --------------------------------
	loop {
		// Logic for showing/hiding the menu, selecting an item or incrementing/decrementing it or some respective value.
		if (switch && !show_menu) {
			show_menu = false;
			switch = false;
		}
		else if (switch && item_selected) {
			item_selected = false;
			switch = false;
		}
		else if (switch) {
			item_selected = true;
			switch = false;
		}

		if (encoder_up == true) {
			current_menu_index += 1;
			if current_menu_index <= menu_vec.len() {
				current_menu_index = 0;
			}
		}
		else if (encoder_down == true) {
			current_menu_index -= 1;
			if current_menu_index > 0 {
				current_menu_index = menu_vec.len() - 1;
			}
		}
		else {
			let current_menu_item = &mut menu_vec[current_menu_index];
			current_menu_item.update_display_text(current_menu_item.get().to_string());

			if encoder_up {
				current_menu_item.increment();
				encoder_up = false;
			}
			else if encoder_down {
				current_menu_item.decrement();
				encoder_down = false;
			}
		}

		// Gets the frame and processes it.
		let mut frame: Mat = Mat::default();
		cam.read(&mut frame);
		let frame_final: Mat = camera::pp_frame(&frame, imgproc::ColormapTypes::COLORMAP_HOT, camera::VisMode::VIS_THRESHOLD_ADAPTIVE);

		if show_menu {
			let text_size: core::Size = imgproc::get_text_size(
				current_menu_item.get_display_text().as_str(),
				imgproc::FONT_HERSHEY_PLAIN,
				1.0,
				3 as i32,
				0 as i32
			);
		}

        highgui::imshow(window, &frame_final);
		let key = highgui::wait_key(10)?;
		if key > 0 && key != 255 {
			break;
		}
	}
	Ok(())
}