# Item Graph

An item graph is a [function graph], whose logic type is an [item].

Instead of storing a single function in each node of the graph, each logic type is a collection of well-defined functions adhering to the [`Item`][`Item`] trait. <!-- Items that build upon other items are ordered through graph dependencies. -->

Combining these concepts contributes to the [strategy]'s outcomes, by enabling the framework to address common issues in each input dimension.

<div style="display: inline-block; padding: 0px 20px 0px 0px;">

<object class="diagram" data="item_graph/item_graph.svg" type="image/svg+xml"></object>

</div>
<div style="display: inline-block; vertical-align: top;">

```rust ,ignore
let graph = {
    let mut graph_builder = ItemGraphBuilder::<XError>::new();
    let [id_1, id_2, id_3, id_4] = graph_builder.add_fns([
        Item1::new(param1).into(),
        Item2::new(/* .. */).into(),
        Item3::new().into(),
        Item4::new().into(),
    ]);
    graph_builder.add_logic_edges([
        (id_1, id_3),
        (id_2, id_3),
        (id_2, id_4),
    ])?;

    graph_builder.build()
};
```

</div>

The remainder of this section explains how using these concepts together allows sensible user facing commands to be created. Available [commands] are documented in the [reference].


[`Item`]: https://docs.rs/peace_cfg/latest/peace_cfg/trait.Item.html
[commands]: ../reference/commands.html
[function graph]: function_graph.html
[item]: item.html
[reference]: ../reference.html
[strategy]: ../background/strategy.html
