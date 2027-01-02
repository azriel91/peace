use std::{fmt::Debug, hash::Hash, io::Write, path::Path, sync::Mutex};

use peace_resource_rt::type_reg::{
    common::UnknownEntriesSome,
    untagged::{DataTypeWrapper, TypeMapOpt, TypeReg},
};
use peace_rt_model_core::{Error, NativeError};
use serde::{de::DeserializeOwned, Serialize};
use tokio::{
    fs::File,
    io::{AsyncReadExt, BufReader, BufWriter},
};
use tokio_util::io::SyncIoBridge;

/// Wrapper around file system operations.
#[derive(Clone, Debug)]
pub struct Storage;

impl Storage {
    /// Reads the file at the given path to string.
    ///
    /// Note: This does not check the file size, so it will use as much memory
    /// as the file size.
    ///
    /// # Parameters
    ///
    /// * `file_path`: Path to the file to read to string.
    pub async fn read_to_string(&self, file_path: &Path) -> Result<String, Error> {
        if file_path.exists() {
            let mut file = File::open(file_path).await.map_err(
                // Tests currently don't cover file system failure cases,
                // e.g. disk space limits.
                #[cfg_attr(coverage_nightly, coverage(off))]
                |error| {
                    let path = file_path.to_path_buf();
                    Error::Native(NativeError::FileOpen { path, error })
                },
            )?;

            let mut buffer = String::new();
            file.read_to_string(&mut buffer).await.map_err(
                #[cfg_attr(coverage_nightly, coverage(off))]
                |error| {
                    Error::Native(NativeError::FileRead {
                        error,
                        path: file_path.to_path_buf(),
                    })
                },
            )?;

            Ok(buffer)
        } else {
            Err(Error::ItemNotExists {
                path: file_path.to_path_buf(),
            })
        }
    }

    /// Reads a serializable item from the given path.
    ///
    /// # Parameters
    ///
    /// * `thread_name`: Name of the thread to use to do the read operation.
    /// * `file_path`: Path to the file to read the serialized item.
    /// * `f_map_err`: Maps the deserialization error (if any) to an [`Error`].
    pub async fn serialized_read<T, F>(
        &self,
        thread_name: String,
        file_path: &Path,
        f_map_err: F,
    ) -> Result<T, Error>
    where
        T: Serialize + DeserializeOwned + Send + Sync,
        F: FnOnce(serde_saphyr::Error) -> Error + Send,
    {
        if file_path.exists() {
            let t = self
                .read_with_sync_api(thread_name, file_path, |file| {
                    serde_saphyr::from_reader::<_, T>(file).map_err(f_map_err)
                })
                .await?;

            Ok(t)
        } else {
            Err(Error::ItemNotExists {
                path: file_path.to_path_buf(),
            })
        }
    }

    /// Reads a serializable item from the given path if the file exists.
    ///
    /// # Parameters
    ///
    /// * `thread_name`: Name of the thread to use to do the read operation.
    /// * `file_path`: Path to the file to read the serialized item.
    /// * `f_map_err`: Maps the deserialization error (if any) to an [`Error`].
    pub async fn serialized_read_opt<T, F>(
        &self,
        thread_name: String,
        file_path: &Path,
        f_map_err: F,
    ) -> Result<Option<T>, Error>
    where
        T: DeserializeOwned + Send + Sync,
        F: FnOnce(serde_saphyr::Error) -> Error + Send,
    {
        if file_path.exists() {
            let t = self
                .read_with_sync_api(thread_name, file_path, |file| {
                    serde_saphyr::from_reader::<_, T>(file).map_err(f_map_err)
                })
                .await?;

            Ok(Some(t))
        } else {
            Ok(None)
        }
    }

    /// Deserializes a typemap from the given path if the file exists.
    ///
    /// # Parameters
    ///
    /// * `thread_name`: Name of the thread to use to do the read operation.
    /// * `type_reg`: Type registry with the stateful deserialization mappings.
    /// * `file_path`: Path to the file to read the serialized item.
    /// * `f_map_err`: Maps the deserialization error (if any) to an [`Error`].
    pub async fn serialized_typemap_read_opt<K, BoxDT, F>(
        &self,
        thread_name: String,
        type_reg: &TypeReg<K, BoxDT>,
        file_path: &Path,
        f_map_err: F,
    ) -> Result<Option<TypeMapOpt<K, BoxDT, UnknownEntriesSome<serde_json::Value>>>, Error>
    where
        K: Clone + Debug + DeserializeOwned + Eq + Hash + Send + Sync + 'static,
        BoxDT: DataTypeWrapper + Send + 'static,
        F: FnOnce(serde_saphyr::Error) -> Error + Send,
    {
        if file_path.exists() {
            let type_map_opt = self
                .read_with_sync_api(thread_name, file_path, |file| {
                    // The deserializer borrows from a `String`, because
                    // borrowing from a reader requires `type_reg` to be
                    // `'static`.
                    let contents = std::io::read_to_string(file).map_err(
                        #[cfg_attr(coverage_nightly, coverage(off))]
                        |error| {
                            let path = file_path.to_path_buf();
                            Error::Native(NativeError::FileRead { path, error })
                        },
                    )?;
                    // Error reports show the source, so the error does not need
                    // a snippet.
                    let options = serde_saphyr::options! { with_snippet: false };
                    let type_map_opt = serde_saphyr::with_deserializer_from_str_with_options(
                        &contents,
                        options,
                        |deserializer| {
                            type_reg
                                .deserialize_map_opt_with_unknowns::<'_, serde_json::Value, _, _>(
                                    deserializer,
                                )
                        },
                    )
                    .map_err(f_map_err)?;

                    Result::<_, Error>::Ok(type_map_opt)
                })
                .await?;

            Ok(Some(type_map_opt))
        } else {
            Ok(None)
        }
    }

    /// Writes a serializable item to the given path.
    ///
    /// # Parameters
    ///
    /// * `thread_name`: Name of the thread to use to do the write operation.
    /// * `file_path`: Path to the file to store the serialized item.
    /// * `t`: Item to serialize.
    /// * `f_map_err`: Maps the serialization error (if any) to an [`Error`].
    pub async fn serialized_write<T, F>(
        &self,
        thread_name: String,
        file_path: &Path,
        t: &T,
        f_map_err: F,
    ) -> Result<(), Error>
    where
        T: Serialize + Send + Sync,
        F: FnOnce(serde_saphyr::SerializeError) -> Error + Send,
    {
        self.write_with_sync_api(thread_name, file_path, |file| {
            serde_saphyr::to_io_writer(file, t).map_err(f_map_err)
        })
        .await?;

        Ok(())
    }

    /// Serializes an item to a string.
    ///
    /// # Parameters
    ///
    /// * `t`: Item to serialize.
    /// * `f_map_err`: Maps the serialization error (if any) to an [`Error`].
    pub fn serialized_write_string<T, F>(&self, t: &T, f_map_err: F) -> Result<String, Error>
    where
        T: Serialize + Send + Sync,
        F: FnOnce(serde_saphyr::SerializeError) -> Error + Send,
    {
        serde_saphyr::to_string(t).map_err(f_map_err)
    }

    /// Reads from a file, bridging to libraries that take a synchronous `Write`
    /// type.
    ///
    /// This method buffers the write, and calls flush on the buffer when the
    /// passed in closure returns.
    pub async fn read_with_sync_api<'f, F, T, E>(
        &self,
        thread_name: String,
        file_path: &Path,
        f: F,
    ) -> Result<T, E>
    where
        F: FnOnce(&mut SyncIoBridge<BufReader<File>>) -> Result<T, E> + Send + 'f,
        T: Send,
        E: From<Error> + Send,
    {
        let file = File::open(file_path).await.map_err(
            // Tests currently don't cover file system failure cases,
            // e.g. disk space limits.
            #[cfg_attr(coverage_nightly, coverage(off))]
            |error| {
                let path = file_path.to_path_buf();
                Error::Native(NativeError::FileOpen { path, error })
            },
        )?;
        let mut sync_io_bridge = SyncIoBridge::new(BufReader::new(file));

        // `tokio::task::spawn_blocking` doesn't work because it needs the
        // closure's environment to be `'static`
        let t = std::thread::scope(move |s| {
            std::thread::Builder::new()
                .name(thread_name)
                .spawn_scoped(s, move || f(&mut sync_io_bridge))
                .map_err(NativeError::StorageSyncThreadSpawn)
                .map_err(Error::Native)?
                .join()
                .map_err(Mutex::new)
                .map_err(NativeError::StorageSyncThreadJoin)
                .map_err(Error::Native)?
        })?;

        Ok(t)
    }

    /// Writes to a file, bridging to libraries that take a synchronous `Write`
    /// type.
    ///
    /// This method buffers the write, and calls flush on the buffer when the
    /// passed in closure returns.
    ///
    /// # Parameters
    ///
    /// * `thread_name`: Name of the thread to use to do the write operation.
    /// * `file_path`: Path to the file to store the serialized item.
    /// * `f`: Function that is given the `Write` implementation to call the
    ///   sync API with.
    pub async fn write_with_sync_api<'f, F, T>(
        &self,
        thread_name: String,
        file_path: &Path,
        f: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(&mut SyncIoBridge<BufWriter<File>>) -> Result<T, Error> + Send + 'f,
        T: Send,
    {
        let file = File::create(file_path).await.map_err(
            // Tests currently don't cover file system failure cases,
            // e.g. disk space limits.
            #[cfg_attr(coverage_nightly, coverage(off))]
            |error| {
                let path = file_path.to_path_buf();
                NativeError::FileCreate { path, error }
            },
        )?;
        let mut sync_io_bridge = SyncIoBridge::new(BufWriter::new(file));

        // `tokio::task::spawn_blocking` doesn't work because it needs the
        // closure's environment to be `'static`
        let t = std::thread::scope(move |s| {
            std::thread::Builder::new()
                .name(thread_name)
                .spawn_scoped(s, move || {
                    let t = f(&mut sync_io_bridge)?;

                    sync_io_bridge.flush().map_err(
                        // Tests currently don't cover file system failure
                        // cases, e.g. disk space limits.
                        #[cfg_attr(coverage_nightly, coverage(off))]
                        |error| {
                            let path = file_path.to_path_buf();
                            NativeError::FileWrite { path, error }
                        },
                    )?;

                    Result::<_, Error>::Ok(t)
                })
                .map_err(NativeError::StorageSyncThreadSpawn)
                .map_err(Error::Native)?
                .join()
                .map_err(Mutex::new)
                .map_err(NativeError::StorageSyncThreadJoin)
                .map_err(Error::Native)?
        })?;

        Ok(t)
    }
}
