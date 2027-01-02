use dioxus::{
    html::{
        button::{button, ButtonExtension},
        events::EventsExtension,
        GlobalAttributesExtension,
    },
    prelude::{component, dioxus_signals, dioxus_vdom, html, rsx, Element, EventHandler, Props},
};

/// The label that users click to switch to that tab.
#[component]
pub fn TabLabel(label: &'static str, selected: bool, on_select: EventHandler<()>) -> Element {
    let selected_classes = if selected {
        "border-t-4 border-t-blue-500"
    } else {
        ""
    };

    rsx! {
        button {
            r#type: "button",
            class: "\
                inline-block \
                h-7 \
                lg:h-9 \
                px-2.5 \
                \
                cursor-pointer \
                border-t \
                border-x \
                border-slate-400 \
                {selected_classes} \
                ",
            onclick: move |_| on_select.call(()),
            "{label}"
        }
    }
}
