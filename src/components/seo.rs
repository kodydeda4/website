use dioxus::prelude::*;

const SITE_URL: &str = "https://kodydeda.com";
const OG_IMAGE: &str = "/images/kody/og-image.png";

#[component]
pub fn Seo(
	title: String,
	description: String,
	path: String,
	#[props(default)] og_title: Option<String>,
	/// Link-preview image; defaults to the site-wide one.
	#[props(default)] image: Option<&'static str>,
) -> Element {
	let og_title = og_title.unwrap_or_else(|| title.clone());
	let url = format!("{SITE_URL}{path}");
	let image = format!("{SITE_URL}{}", image.unwrap_or(OG_IMAGE));

	rsx! {
		document::Title { "{title}" }
		document::Meta { name: "description", content: "{description}" }
		document::Meta { property: "og:title", content: "{og_title}" }
		document::Meta { property: "og:description", content: "{description}" }
		document::Meta { property: "og:url", content: "{url}" }
		document::Meta { property: "og:site_name", content: "Kody Deda" }
		document::Meta { property: "og:type", content: "website" }
		document::Meta { property: "og:image", content: "{image}" }
		document::Meta { name: "twitter:card", content: "summary_large_image" }
		document::Meta { name: "twitter:title", content: "{og_title}" }
		document::Meta { name: "twitter:description", content: "{description}" }
		document::Meta { name: "twitter:image", content: "{image}" }
	}
}
