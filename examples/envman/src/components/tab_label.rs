use dioxus::{
    html::{
        input::input,
        label::{label, LabelExtension},
        GlobalAttributesExtension,
    },
    prelude::{component, dioxus_signals, dioxus_vdom, html, rsx, Element, InputExtension, Props},
};

/// The label that users click to switch to that tab.
#[component]
pub fn TabLabel(
    tab_group_name: &'static str,
    tab_id: &'static str,
    label: &'static str,
    #[props(default)] checked: bool,
) -> Element {
    // The `peer/{tab_id}` and `peer-checked/{tab_id}` classes are written out
    // in full in `tailwind.css`, because tailwind cannot see interpolated class
    // names.
    let tab_classes = format!("peer/{tab_id} hidden");
    let label_classes = format!(
        "\
        inline-block \
        h-7 \
        lg:h-9 \
        px-2.5 \
        \
        cursor-pointer \
        border-t \
        border-x \
        border-slate-400 \
        \
        peer-checked/{tab_id}:border-t-4 \
        peer-checked/{tab_id}:border-t-blue-500 \
        "
    );

    rsx! {
        input {
            r#type: "radio",
            name: tab_group_name,
            id: tab_id,
            class: "{tab_classes}",
            checked,
        }
        label {
            r#for: tab_id,
            class: "{label_classes}",
            "{label}"
        }
    }
}
