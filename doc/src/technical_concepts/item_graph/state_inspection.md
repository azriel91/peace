# State Inspection

> Before applying a change, you should understand the current state, and what the change will do.

To discover the current state of all items, `Item::try_state_current` is run for each item concurrently.

```rust ,ignore
let graph = /* .. */;
let resources = /* .. */;

let resources = StatesDiscoverCmd::current(graph, resources).await?;
```

<div style="display: inline-block; padding: 0px 20px 0px 0px;">
<br />

<object class="diagram" data="state_inspection/inspect_start.svg" type="image/svg+xml"></object>

</div>
<div style="display: inline-block; vertical-align: top;">

```rust ,ignore
// Item1::StateCurrentFn::try_exec
let exists = param1.path().exists();
Ok(State::new(exists, ()))

// Item2::StateCurrentFn::try_exec
let instance_url = discover(param2).await?;
Ok(State::new(Some(instance_url), ()))

// Item3::StateCurrentFn::try_exec
let version = reqwest::get(instance_url).await?;
Ok(State::new(version, ()))

// ..
```

</div>

When all states have been collected, they are presented to the user:

```yaml
state1: exists
state2: 1.2.3.4
state3: 1.0.0
state4: abcdef0123456
```
