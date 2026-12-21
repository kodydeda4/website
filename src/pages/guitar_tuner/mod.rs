use crate::apps::APPS;
use crate::components::AppStorePage;
use dioxus::prelude::*;

#[component]
pub fn GuitarTuner() -> Element {
	rsx! {
		AppStorePage {
			app: APPS[1].clone(),
			path: "/guitar-tuner",
			app_store_url: "https://apps.apple.com/us/app/accutune-guitar-tuner/id6472688914",
			github_url: "https://github.com/kodydeda4/guitar-tuner",
			screenshots: [
				"/images/apps/guitar-tuner/screenshot-1.webp",
				"/images/apps/guitar-tuner/screenshot-2.webp",
				"/images/apps/guitar-tuner/screenshot-3.webp",
			],
		}
	}
}
