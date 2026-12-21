use crate::apps::APPS;
use crate::components::AppStorePage;
use dioxus::prelude::*;

#[component]
pub fn PegPuzzleClassic() -> Element {
	rsx! {
		AppStorePage {
			app: APPS[2].clone(),
			path: "/peg-puzzle-classic",
			app_store_url: "https://apps.apple.com/us/app/peg-puzzle-classic/id6469359729",
			github_url: "https://github.com/kodydeda4/peg-puzzle-classic",
			screenshots: [
				"/images/apps/peg-puzzle-classic/screenshot-1.webp",
				"/images/apps/peg-puzzle-classic/screenshot-2.webp",
				"/images/apps/peg-puzzle-classic/screenshot-3.webp",
			],
		}
	}
}
