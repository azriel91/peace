# Inputs and Outputs

For items to be reusable, its inputs and outputs are API.

<object class="diagram" data="inputs_and_outputs/item_params_and_state.svg" type="image/svg+xml"></object>

### Item API

```rust ,ignore
impl<Id> Item for FileDownloadItem<Id>
{
    type Params<'exec> = FileDownloadParams<Id>;
    type State = FileDownloadState;
    // ..
}
```

<div class="column_half">

Input:

```rust ,ignore
pub struct FileDownloadParams<Id> {
    src: Url,
    dest: PathBuf,
    marker: PhantomData<Id>,
}



```

</div><div class="column_half">

Output:

```rust ,ignore
pub enum FileDownloadState {
    None,
    Some {
        path: PathBuf,
        md5: Md5Sum,
    },
}
```

</div>
