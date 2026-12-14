use serde::Deserialize;
use std::collections::HashMap;
use std::mem;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    window,
    Document,
    Element,
    HtmlElement,
    HtmlImageElement,
    Response,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Snap {
    Left,
    Right,
}

#[derive(Debug, Deserialize)]
struct Member {
    name: String,
    instruments: String,
    bio: String,
    picture: String,
    snap: Snap,
}

type BandSections = HashMap<String, Vec<Member>>;

#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    let window = window().unwrap();

    let response = JsFuture::from(
        window.fetch_with_str("Data/members.json")
    )
    .await?
    .dyn_into::<Response>()?;

    let json = JsFuture::from(response.json()?).await?;

    let sections: BandSections = 
        serde_wasm_bindgen::from_value(json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

    render_members(sections)?;

    Ok(())
}

fn render_members(sections: BandSections) -> Result<(), JsValue> {
    let document = window()
        .unwrap()
        .document()
        .unwrap();

    let container = document.get_element_by_id("members-container").ok_or("members-container not found")?;

    for (section_name, members) in sections {
        render_section(
            &document,
            &container,
            &section_name,
            members,
        )?;

    }

    Ok(())
}

fn render_section(
    document: &Document,
    container: &Element,
    section_name: &str,
    members: Vec<Member>,
) -> Result<(), JsValue> {
    let heading = document.create_element("h2")?;
    heading.set_text_content(Some(section_name));
    container.append_child(&heading)?;

    for member in members {
        render_member(
            document,
            container,
            member,
        )?;
    }

    let clear_div = document.create_element("div")?;
    clear_div
        .dyn_ref::<HtmlElement>()
        .unwrap()
        .style()
        .set_property("clear", "both");

    container.append_child(&clear_div)?;

    Ok(())
}

fn render_member(
    document: &Document,
    container: &Element,
    member: Member,
) -> Result<(), JsValue> {
    let item_box = document.create_element("div")?;

    match member.snap {
        Snap::Left => {
            item_box.class_list().add_1("snap-left")?;
        }
        Snap::Right => {
            item_box.class_list().add_1("snap-right")?;
        }
    }

    let h3 = document.create_element("h3")?;
    h3.set_text_content(Some(&member.name));
    item_box.append_child(&h3)?;

    let h4 = document.create_element("h4")?;
    h4.set_text_content(Some(&format!("Instruments: {}", member.instruments)));
    item_box.append_child(&h4)?;

    if !member.picture.trim().is_empty() {
        let img: HtmlImageElement =
            document
                .create_element("img")?
                .dyn_into()?;
        
        img.set_src(&member.picture);
        img.set_alt(&member.name);

        img.style()
            .set_property("max-width", "200px")?;

        item_box.append_child(&img)?;
    }

    if !member.bio.trim().is_empty() {
        let p = document.create_element("p")?;
        p.set_text_content(Some(&member.bio));
        item_box.append_child(&p);
    }

    container.append_child(&item_box)?;
    
    Ok(())
}