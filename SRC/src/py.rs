// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The PyO3 adapter (feature `python`, off by default; nothing enables it).
//!
//! Hands a parsed TLV tree to Python as nested dicts:
//! `{tag, is_constructed, class, value}` where `value` is `bytes` or a list of
//! the same. Split out of `tree.rs` on 2026-10-30 so the BER walker carries no
//! PyO3. A caller that re-mounts it in oaRustCore gets the names the old
//! imports used: class `EmberParser`, module `oaembertree_rs`.

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};

use crate::tree::{read_tlv, BerTlv, BerValue};

#[pyclass]
struct EmberParser;

#[pymethods]
impl EmberParser {
    #[new]
    fn new() -> Self {
        EmberParser
    }

    /// The first TLV of `data` as a dict, or `None` when it does not parse.
    /// Anything after the first top-level TLV is discarded (Ember+ frames a
    /// tree as a single root).
    fn parse_ber_payload<'py>(&self, py: Python<'py>, data: &'py [u8]) -> PyResult<Option<Bound<'py, PyDict>>> {
        match read_tlv(data) {
            Ok((tlv, _)) => Ok(Some(to_py_dict(&tlv, py)?)),
            Err(_) => Ok(None),
        }
    }
}

fn to_py_dict<'py>(tlv: &BerTlv<'_>, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new_bound(py);
    dict.set_item("tag", tlv.tag)?;
    dict.set_item("is_constructed", tlv.is_constructed)?;
    dict.set_item("class", tlv.class)?;
    match &tlv.value {
        BerValue::Primitive(p) => dict.set_item("value", PyBytes::new_bound(py, p))?,
        BerValue::Constructed(children) => {
            let list = PyList::empty_bound(py);
            for child in children {
                list.append(to_py_dict(child, py)?)?;
            }
            dict.set_item("value", list)?;
        }
    }
    Ok(dict)
}

#[pymodule]
pub fn oaembertree_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<EmberParser>()?;
    Ok(())
}
