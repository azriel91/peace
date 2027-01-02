use disposition_input_model::InputDiagram;

/// A diagram of a flow, and the SVG that it is rendered to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowDiagram {
    /// Things, edges, and styles that the SVG is rendered from.
    pub input_diagram: InputDiagram<'static>,
    /// SVG markup, e.g. `"<svg ..>..</svg>"`.
    ///
    /// Empty when the SVG could not be generated.
    pub svg: String,
    /// Number that is different for every SVG that the server renders, e.g.
    /// `3`.
    pub revision: u64,
}
