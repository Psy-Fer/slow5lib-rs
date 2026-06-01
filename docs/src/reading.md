# Reading

slow5lib exposes two reader types covering two distinct access patterns.

- **[Sequential access](sequential.md)** -- `Slow5Reader`, iterates records in file order. The entry point for most pipelines.
- **[Indexed random access](indexed.md)** -- `Slow5IndexedReader`, fetches individual records by read ID. `Send + Sync`, safe to call from multiple threads concurrently.
- **[Auxiliary fields](aux_fields.md)** -- per-read metadata stored alongside the signal.

Both readers work on `.slow5` text files and `.blow5` binary files. The format is detected from the file contents, not the extension.
