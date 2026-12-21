use dioxus::prelude::*;

use components::{Footer, Navbar, THEME_SCRIPT};
use pages::{GuitarTuner, Home, PegPuzzleClassic, Redfin};

mod apps;
mod components;
mod pages;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/redfin")]
        Redfin {},
        #[route("/guitar-tuner")]
        GuitarTuner {},
        #[route("/peg-puzzle-classic")]
        PegPuzzleClassic {},
}

const ICON: Asset = asset!("/assets/icon.jpg");
const APPLE_ICON: Asset = asset!("/assets/apple-icon.jpg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
	dioxus::LaunchBuilder::new()
		// Static site generation: `dx bundle --ssg` asks the server for every route
		// in `static_routes` and writes each one out as pre-rendered HTML, so the
		// <head> tags (title, Open Graph) are present without running JavaScript.
		.with_cfg(server_only! {
			ServeConfig::builder().incremental(
				dioxus::server::IncrementalRendererConfig::new()
					.static_dir(std::env::current_exe().unwrap().parent().unwrap().join("public"))
					.clear_cache(false),
			)
		})
		.launch(App);
}

/// Routes to pre-render. Called by the CLI during `dx bundle --ssg`.
#[post("/api/static_routes")]
async fn static_routes() -> Result<Vec<String>, ServerFnError> {
	Ok(Route::static_routes().iter().map(ToString::to_string).collect())
}

#[component]
fn App() -> Element {
	rsx! {
		document::Script { {THEME_SCRIPT} }
		document::Link { rel: "icon", href: ICON }
		document::Link { rel: "apple-touch-icon", href: APPLE_ICON }
		document::Stylesheet { href: TAILWIND_CSS }
		document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }

		Router::<Route> {}
	}
}

#[component]
fn Shell() -> Element {
	rsx! {
		div { class: "flex min-h-screen flex-col",
			div { class: "flex flex-1 flex-col",
				Navbar {}
				Outlet::<Route> {}
			}
			Footer {}
		}
	}
}
