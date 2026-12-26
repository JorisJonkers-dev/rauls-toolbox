// SPDX-License-Identifier: GPL-3.0-only

//! What Python sees. Every class is a thin cover of the Rust beside it, and everything that reads a file goes through
//! [`answer`], so that a damaged file and a panic are both an exception with the path.
//!
//! The comments on the classes and functions are their help in Python. `rauls_toolbox.pyi` says the same to an editor, and
//! `tests/test_types.py` compares the two.

#![expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 makes the arguments of a call from what Python gives, so a function owns them"
)]

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvdata_records::{Game, Value};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyKeyError, PyOSError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};

use crate::failure::{Failure, guarded};
use crate::loaded::Loaded;
use crate::{conflicts, folder, record};

create_exception!(
    rauls_toolbox,
    PluginError,
    PyException,
    "A plugin file is damaged, or is no plugin.\n\n`path` is the file and `reason` says what is wrong with it."
);

/// Read plugins, a load order and conflicts of Fallout: New Vegas and Fallout 3.
#[pymodule]
mod rauls_toolbox {
    #[pymodule_export]
    use super::{
        Conflict, Field, FileConflict, LoadOrder, ModConflicts, Plugin, PluginError, Record,
        conflicts_of_mods,
    };
}

/// Works without holding up other threads of Python, and turns what goes wrong into an exception.
fn answer<T: Send>(
    py: Python<'_>,
    work: impl FnOnce() -> Result<T, Failure> + Send,
) -> PyResult<T> {
    py.detach(|| guarded(None, work))
        .map_err(|failure| exception(py, failure))
}

fn exception(py: Python<'_>, failure: Failure) -> PyErr {
    let with = |error: PyErr, attributes: &[(&str, Bound<'_, PyAny>)]| {
        for (name, value) in attributes {
            if let Err(failed) = error.value(py).setattr(*name, value) {
                return failed;
            }
        }
        error
    };
    match failure {
        Failure::Asked(what) => PyValueError::new_err(what),
        Failure::Fault(what) => PyRuntimeError::new_err(what),
        Failure::Damaged { path, reason } => {
            let error = PluginError::new_err(format!("{}: {reason}", path.display()));
            match (path.into_pyobject(py), reason.into_pyobject(py)) {
                (Ok(path), Ok(reason)) => {
                    with(error, &[("path", path), ("reason", reason.into_any())])
                }
                (Err(failed), _) => failed,
                (_, Err(never)) => match never {},
            }
        }
        Failure::System { path, error } => {
            // 2 says on every system that there is no such file.
            let missing = error.kind() == ErrorKind::NotFound;
            let number = error.raw_os_error().or(missing.then_some(2));
            if let Some(number) = number {
                let text = error.to_string();
                let text = text.split(" (os error").next().unwrap_or_default();
                // Python chooses the class, such as FileNotFoundError, by the number. Windows reads the last one.
                PyOSError::new_err((number, text.to_owned(), path, number))
            } else {
                let text = format!("{}: {error}", path.display());
                let error = PyErr::from(std::io::Error::new(error.kind(), text));
                match path.into_pyobject(py) {
                    Ok(path) => with(error, &[("filename", path)]),
                    Err(failed) => failed,
                }
            }
        }
    }
}

fn game_of(name: &str) -> PyResult<Game> {
    match name.to_ascii_lowercase().as_str() {
        "falloutnv" => Ok(Game::FalloutNewVegas),
        "fallout3" => Ok(Game::Fallout3),
        _ => Err(PyValueError::new_err(format!(
            "there is no game {name:?}: write \"FalloutNV\" or \"Fallout3\""
        ))),
    }
}

/// A plugin file (.esm or .esp) and its records.
///
/// `for record in plugin` walks all records in the order of the file, and `len(plugin)` counts them. A damaged file is
/// a `PluginError`, a missing one a `FileNotFoundError`.
#[pyclass(frozen, module = "rauls_toolbox")]
struct Plugin {
    loaded: Arc<Loaded>,
}

impl Plugin {
    fn file(&self) -> &crate::loaded::PluginFile {
        &self.loaded.files()[0]
    }
}

#[pymethods]
impl Plugin {
    #[new]
    #[pyo3(signature = (path, *, game = "FalloutNV"))]
    fn new(py: Python<'_>, path: PathBuf, game: &str) -> PyResult<Self> {
        let game = game_of(game)?;
        let loaded = answer(py, || Loaded::read(std::slice::from_ref(&path), game))?;
        Ok(Self {
            loaded: Arc::new(loaded),
        })
    }

    /// Where the file is.
    #[getter]
    fn path(&self) -> &Path {
        &self.file().path
    }

    /// The file name, such as "MyMod.esp".
    #[getter]
    fn name(&self) -> &str {
        self.file().name.as_str()
    }

    /// The names of its masters, in order.
    #[getter]
    fn masters(&self) -> Vec<String> {
        self.file().masters()
    }

    /// Whether it is marked as a master, whatever the ending of its name is.
    #[getter]
    fn is_master(&self) -> bool {
        self.file().header.is_master()
    }

    /// The author, or None.
    #[getter]
    fn author(&self) -> Option<String> {
        let header = &self.file().header;
        header.author_text(nvdata_esm::Encoding::Windows1252)
    }

    /// The description, or None.
    #[getter]
    fn description(&self) -> Option<String> {
        let header = &self.file().header;
        header.description_text(nvdata_esm::Encoding::Windows1252)
    }

    /// What is odd about the file without being damage, one sentence each.
    #[getter]
    fn problems(&self) -> Vec<String> {
        self.loaded.problems()
    }

    /// Walk its records in the order of the file; with a type such as "WEAP" only those.
    #[pyo3(signature = (r#type = None))]
    fn records(&self, r#type: Option<&str>) -> PyResult<Records> {
        Ok(Records(self.loaded.all(r#type).map_err(asked)?))
    }

    /// The record with this form ID, or None.
    ///
    /// A form ID is the plugin that a record comes from and its number there, such as "MyMod.esp:000801".
    fn record(&self, py: Python<'_>, form_id: &str) -> PyResult<Option<Record>> {
        let found = answer(py, || self.loaded.winner(form_id))?;
        Ok(found.map(Record::from))
    }

    fn __iter__(&self) -> PyResult<Records> {
        self.records(None)
    }

    fn __len__(&self) -> usize {
        self.loaded.count()
    }

    fn __repr__(&self) -> String {
        format!(
            "<Plugin {:?}, {} records>",
            self.name(),
            self.loaded.count()
        )
    }
}

/// A failure of a call that reads no file.
fn asked(failure: Failure) -> PyErr {
    PyValueError::new_err(failure.to_string())
}

/// What a walk gives to Python.
#[pyclass(module = "rauls_toolbox")]
struct Records(record::Walk);

#[pymethods]
impl Records {
    fn __iter__(this: PyRef<'_, Self>) -> PyRef<'_, Self> {
        this
    }

    fn __next__(&mut self, py: Python<'_>) -> PyResult<Option<Record>> {
        let next = answer(py, || self.0.next().transpose())?;
        Ok(next.map(Record::from))
    }
}

/// One record as one plugin has it.
///
/// `record["DATA"]` is the value of its first field of that type.
#[pyclass(frozen, module = "rauls_toolbox")]
struct Record(Arc<record::Record>);

impl From<record::Record> for Record {
    fn from(record: record::Record) -> Self {
        Self(Arc::new(record))
    }
}

impl Record {
    /// The places of the fields, of one type or of all.
    fn places(&self, py: Python<'_>, kind: Option<&str>) -> PyResult<Vec<usize>> {
        let fields = answer(py, || self.0.fields())?;
        let wanted = fields
            .iter()
            .enumerate()
            .filter(|(_, field)| kind.is_none_or(|kind| field.kind == kind));
        Ok(wanted.map(|(at, _)| at).collect())
    }

    fn first<'py>(&self, py: Python<'py>, kind: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
        let first = self.places(py, Some(kind))?.first().copied();
        first.map(|at| self.field(at).value(py)).transpose()
    }

    fn field(&self, at: usize) -> Field {
        Field {
            record: Arc::clone(&self.0),
            at,
        }
    }
}

#[pymethods]
impl Record {
    /// The record type, such as "WEAP".
    #[getter]
    fn r#type(&self) -> String {
        self.0.kind()
    }

    /// The form ID: the plugin that the record comes from and its number there, such as "MyMod.esp:000801".
    #[getter]
    fn form_id(&self) -> String {
        self.0.form_id()
    }

    /// The name of the plugin that has this version of the record.
    #[getter]
    fn plugin(&self) -> &str {
        self.0.plugin()
    }

    /// The editor ID, or None.
    #[getter]
    fn editor_id(&self, py: Python<'_>) -> PyResult<Option<String>> {
        let text = answer(py, || self.0.text("EDID"))?;
        Ok(text.map(str::to_owned))
    }

    /// The name that a player sees, or None.
    #[getter]
    fn name(&self, py: Python<'_>) -> PyResult<Option<String>> {
        let text = answer(py, || self.0.text("FULL"))?;
        Ok(text.map(str::to_owned))
    }

    /// Whether this version marks the record as deleted.
    #[getter]
    fn deleted(&self) -> bool {
        self.0.deleted()
    }

    /// The flags of the record as a number.
    #[getter]
    fn flags(&self) -> u32 {
        self.0.flags()
    }

    /// The names of the flags that are set, as far as they are known.
    #[getter]
    fn flag_names(&self) -> Vec<&str> {
        self.0.flag_names()
    }

    /// All fields in the order of the file.
    #[getter]
    fn fields(&self, py: Python<'_>) -> PyResult<Vec<Field>> {
        let places = self.places(py, None)?;
        Ok(places.into_iter().map(|at| self.field(at)).collect())
    }

    /// The value of the first field of this type, or `default`.
    #[pyo3(signature = (r#type, default = None))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        r#type: &str,
        default: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let value = self.first(py, r#type)?.or(default);
        Ok(value.unwrap_or_else(|| py.None().into_bound(py)))
    }

    /// The values of all fields of this type, in the order of the file.
    fn all<'py>(&self, py: Python<'py>, r#type: &str) -> PyResult<Vec<Bound<'py, PyAny>>> {
        let places = self.places(py, Some(r#type))?;
        places
            .into_iter()
            .map(|at| self.field(at).value(py))
            .collect()
    }

    fn __getitem__<'py>(&self, py: Python<'py>, r#type: &str) -> PyResult<Bound<'py, PyAny>> {
        self.first(py, r#type)?
            .ok_or_else(|| PyKeyError::new_err(r#type.to_owned()))
    }

    fn __contains__(&self, py: Python<'_>, r#type: &str) -> PyResult<bool> {
        Ok(!self.places(py, Some(r#type))?.is_empty())
    }

    fn __repr__(&self) -> String {
        format!(
            "<Record {} {:?} of {:?}>",
            self.0.kind(),
            self.0.form_id(),
            self.0.plugin()
        )
    }
}

/// One field of a record: what the format calls a subrecord.
#[pyclass(frozen, module = "rauls_toolbox")]
struct Field {
    record: Arc<record::Record>,
    at: usize,
}

impl Field {
    fn read(&self) -> PyResult<&record::Field> {
        // The place came from the list of the fields, which is read once and kept.
        let field = self.record.fields().map(|fields| &fields[self.at]);
        field.map_err(asked)
    }
}

#[pymethods]
impl Field {
    /// The type, such as "DATA".
    #[getter]
    fn r#type(&self) -> PyResult<&str> {
        Ok(&self.read()?.kind)
    }

    /// What the field is about, such as "Editor ID", or None when it is not known.
    #[getter]
    fn name(&self) -> PyResult<Option<&str>> {
        Ok(self.read()?.name.as_deref())
    }

    /// The value as plain Python: a number, a text, a dict of parts, a list. The bytes when the layout is not known.
    #[getter]
    fn value<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let field = self.read()?;
        match &field.value {
            Some(value) => plain(py, &self.record, value),
            None => self.data(py).map(Bound::into_any),
        }
    }

    /// The bytes in the file.
    #[getter]
    fn data<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        Ok(PyBytes::new(py, &self.read()?.data))
    }

    /// Why the value is bytes, or what is odd about it. None when the field was understood.
    #[getter]
    fn problem(&self) -> PyResult<Option<&str>> {
        Ok(self.read()?.problem.as_deref())
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let value = self.value(py)?.repr()?;
        Ok(format!("<Field {} {value}>", self.r#type()?))
    }
}

/// A value of a field as Python has it itself. The depth is bounded by the layouts.
fn plain<'py>(
    py: Python<'py>,
    record: &record::Record,
    value: &Value,
) -> PyResult<Bound<'py, PyAny>> {
    Ok(match value {
        Value::Unsigned(number) => number.into_pyobject(py)?.into_any(),
        Value::Signed(number) => number.into_pyobject(py)?.into_any(),
        Value::Float32(number) => shortest(*number).into_pyobject(py)?.into_any(),
        Value::Float64(number) => number.into_pyobject(py)?.into_any(),
        Value::FormId(raw) => record.text_of(*raw).into_pyobject(py)?.into_any(),
        Value::Text(text) => text.into_pyobject(py)?.into_any(),
        Value::TextList(texts) => PyList::new(py, texts)?.into_any(),
        Value::Bytes(bytes) => PyBytes::new(py, bytes).into_any(),
        Value::Struct(parts) => {
            let dict = PyDict::new(py);
            for (name, value) in parts {
                dict.set_item(name, plain(py, record, value)?)?;
            }
            dict.into_any()
        }
        Value::Array(values) => {
            let values = values.iter().map(|value| plain(py, record, value));
            PyList::new(py, values.collect::<PyResult<Vec<_>>>()?)?.into_any()
        }
        Value::Enum {
            name: Some(name), ..
        } => name.into_pyobject(py)?.into_any(),
        Value::Enum { raw, name: None } => raw.into_pyobject(py)?.into_any(),
        Value::Flags {
            set, unknown_bits, ..
        } => {
            let list = PyList::new(py, set)?;
            for bit in (0..u64::BITS).map(|bit| 1_u64 << bit) {
                if unknown_bits & bit != 0 {
                    list.append(bit)?;
                }
            }
            list.into_any()
        }
    })
}

/// The shortest number that is stored as these 32 bits: 0.1 and not 0.10000000149011612.
fn shortest(number: f32) -> f64 {
    number.to_string().parse().unwrap_or(f64::from(number))
}

/// Plugins in the order in which they load, the first to load first. The last one that has a record wins.
#[pyclass(frozen, module = "rauls_toolbox")]
struct LoadOrder {
    loaded: Arc<Loaded>,
}

impl LoadOrder {
    fn read(paths: &[PathBuf], game: Game) -> Result<Self, Failure> {
        Ok(Self {
            loaded: Arc::new(Loaded::read(paths, game)?),
        })
    }
}

/// How `LoadOrder.from_folder` can be told the order.
#[derive(FromPyObject)]
enum Order {
    #[pyo3(transparent)]
    File(PathBuf),
    #[pyo3(transparent)]
    Names(Vec<String>),
}

#[pymethods]
impl LoadOrder {
    #[new]
    #[pyo3(signature = (paths, *, game = "FalloutNV"))]
    fn new(py: Python<'_>, paths: Vec<PathBuf>, game: &str) -> PyResult<Self> {
        let game = game_of(game)?;
        answer(py, || Self::read(&paths, game))
    }

    /// The plugins in a folder such as Data.
    ///
    /// `order` is a list of their names, or the path of a loadorder.txt or plugins.txt; then only those plugins count.
    /// Without it all plugins in the folder count, masters first and then by the time of the file, as in the game.
    #[staticmethod]
    #[pyo3(signature = (folder, order = None, *, game = "FalloutNV"))]
    fn from_folder(
        py: Python<'_>,
        folder: PathBuf,
        order: Option<Order>,
        game: &str,
    ) -> PyResult<Self> {
        let game = game_of(game)?;
        answer(py, || {
            let paths = match order {
                Some(Order::File(list)) => folder::by_name(&folder, &folder::names_in(&list)?),
                Some(Order::Names(names)) => folder::by_name(&folder, &names),
                None => folder::in_the_order_of_the_game(&folder),
            };
            Self::read(&paths?, game)
        })
    }

    /// The names of the plugins, the first to load first.
    #[getter]
    fn plugins(&self) -> Vec<&str> {
        let files = self.loaded.files().iter();
        files.map(|file| file.name.as_str()).collect()
    }

    /// The masters that a plugin names and that are not in the load order. The game does not start like that.
    #[getter]
    fn missing_masters(&self) -> Vec<&str> {
        self.loaded.missing_masters().collect()
    }

    /// What is odd about the plugins without being damage, one sentence each.
    #[getter]
    fn problems(&self) -> Vec<String> {
        self.loaded.problems()
    }

    /// Walk the records as they win; with a type such as "WEAP" only those.
    ///
    /// A record that several plugins have comes once, as the last of them has it.
    #[pyo3(signature = (r#type = None))]
    fn records(&self, r#type: Option<&str>) -> PyResult<Records> {
        Ok(Records(self.loaded.winners(r#type).map_err(asked)?))
    }

    /// The version of a record that wins, or None when no plugin has the record.
    ///
    /// Look at `deleted`: the version that wins can delete the record.
    fn winner(&self, py: Python<'_>, form_id: &str) -> PyResult<Option<Record>> {
        let winner = answer(py, || self.loaded.winner(form_id))?;
        Ok(winner.map(Record::from))
    }

    /// Every version of a record in load order. The last one wins.
    fn versions(&self, py: Python<'_>, form_id: &str) -> PyResult<Vec<Record>> {
        answer(py, || {
            let versions = self.loaded.versions(form_id)?;
            versions.map(|one| one.map(Record::from)).collect()
        })
    }

    /// The records that two or more plugins change. With names of plugins only those that each of them changes.
    ///
    /// The plugin that a record comes from does not count: to change a record of its master is what a plugin is for.
    #[pyo3(signature = (*plugins))]
    fn conflicts(&self, py: Python<'_>, plugins: Vec<String>) -> PyResult<Vec<Conflict>> {
        answer(py, || {
            let slots = plugins.iter().map(|name| self.loaded.slot(name));
            let parties = slots.map(|slot| slot.map(|slot| [slot].into()));
            let found = self
                .loaded
                .conflicts(&parties.collect::<Result<Vec<_>, _>>()?);
            Ok(found.into_iter().map(Conflict).collect())
        })
    }

    fn __repr__(&self) -> String {
        format!("<LoadOrder of {} plugins>", self.loaded.files().len())
    }
}

/// A record that two or more plugins change.
#[pyclass(frozen, module = "rauls_toolbox")]
struct Conflict(conflicts::Conflict);

#[pymethods]
impl Conflict {
    /// The form ID of the record, such as "MyMod.esp:000801".
    #[getter]
    fn form_id(&self) -> String {
        self.0.form_id()
    }

    /// The record type, such as "WEAP".
    #[getter]
    fn r#type(&self) -> String {
        self.0.kind()
    }

    /// The names of the plugins that change it, in load order.
    #[getter]
    fn plugins(&self) -> Vec<&str> {
        self.0.plugins()
    }

    /// The name of the plugin that wins.
    #[getter]
    fn winner(&self) -> &str {
        self.0.winner()
    }

    /// The record as each of `plugins` has it, in the same order.
    fn records(&self, py: Python<'_>) -> PyResult<Vec<Record>> {
        answer(py, || {
            let records = self.0.records();
            records.map(|one| one.map(Record::from)).collect()
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "<Conflict {} {:?}, {:?} wins>",
            self.0.kind(),
            self.0.form_id(),
            self.0.winner()
        )
    }
}

/// A file that two Mods both have.
#[pyclass(frozen, module = "rauls_toolbox")]
struct FileConflict(conflicts::FileConflict);

#[pymethods]
impl FileConflict {
    /// The path of the file in the Mod, with "/" between the folders.
    #[getter]
    fn path(&self) -> &str {
        &self.0.path
    }

    /// The name of the Mod whose file is used.
    #[getter]
    fn winner(&self) -> &str {
        &self.0.winner
    }

    /// The name of the Mod whose file is not used.
    #[getter]
    fn loser(&self) -> &str {
        &self.0.loser
    }

    fn __repr__(&self) -> String {
        format!("<FileConflict {:?}, {:?} wins>", self.0.path, self.0.winner)
    }
}

/// What two Mods both change.
#[pyclass(frozen, module = "rauls_toolbox")]
struct ModConflicts(conflicts::ModConflicts);

#[pymethods]
impl ModConflicts {
    /// The files that both have, by path.
    #[getter]
    fn files(&self) -> Vec<FileConflict> {
        self.0.files.iter().cloned().map(FileConflict).collect()
    }

    /// The records that the plugins of both change.
    #[getter]
    fn records(&self) -> Vec<Conflict> {
        self.0.records.iter().cloned().map(Conflict).collect()
    }

    /// The plugins of both that the given `load_order` does not have. Their records are not compared.
    #[getter]
    fn missing_plugins(&self) -> Vec<String> {
        self.0.missing_plugins.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "<ModConflicts: {} files, {} records>",
            self.0.files.len(),
            self.0.records.len()
        )
    }
}

/// The conflicts of two Mods, each a folder as Mod Organizer 2 has them.
///
/// The files of `second` win, as those of a Mod that is further down in the list. Without a `load_order` the plugins of
/// `second` load after those of `first`, and masters before the others. With one it says which record wins, and the
/// records are those of its own plugins; look at `missing_plugins` for those that it does not have.
#[pyfunction]
#[pyo3(name = "conflicts", signature = (first, second, *, load_order = None, game = "FalloutNV"))]
fn conflicts_of_mods(
    py: Python<'_>,
    first: PathBuf,
    second: PathBuf,
    load_order: Option<PyRef<'_, LoadOrder>>,
    game: &str,
) -> PyResult<ModConflicts> {
    let game = game_of(game)?;
    let order = load_order.map(|order| Arc::clone(&order.loaded));
    let found = answer(py, || {
        conflicts::between(&first, &second, order.as_ref(), game)
    })?;
    Ok(ModConflicts(found))
}
