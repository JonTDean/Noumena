//! Lifecycle export signatures, checked at compile time so an incompatible guest is refused
//! before it can be scheduled rather than failing on its first call.
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use wasmtime::{
    Engine,
    component::{
        Component,
        types::{ComponentFunc, ComponentItem, Type},
    },
};

pub(crate) fn verify_server_exports(engine: &Engine, component: &Component) -> HostResult<()> {
    for required in ["initialize", "plan", "run-system", "migrate-state"] {
        let params = scalar_export(engine, component, required)?;
        let ok = match required {
            "initialize" => params.is_empty(),
            "plan" | "run-system" => {
                params.len() == 2 && params[0] == Type::String && is_list(&params[1], is_u8)
            }
            _ => {
                params.len() == 3
                    && params[0] == Type::U32
                    && params[1] == Type::U32
                    && is_list(&params[2], is_u8)
            }
        };
        if !ok {
            return Err(incompatible(format!(
                "export `{required}` has incompatible parameter types"
            )));
        }
    }
    Ok(())
}

/// `present: func(tick: u64, instances: list<instance>, input: list<input-event>) -> u32`.
pub(crate) fn verify_client_exports(engine: &Engine, component: &Component) -> HostResult<()> {
    let params = scalar_export(engine, component, "present")?;
    let ok = params.len() == 3
        && params[0] == Type::U64
        && is_list(&params[1], is_instance)
        && is_list(&params[2], is_input_event);
    if !ok {
        return Err(incompatible("incompatible `present` signature"));
    }
    Ok(())
}

/// The parameter types of a synchronous function export returning a scalar `u32` status.
fn scalar_export(engine: &Engine, component: &Component, name: &str) -> HostResult<Vec<Type>> {
    let ty = component.component_type();
    let Some(export) = ty.get_export(engine, name) else {
        return Err(incompatible(format!("missing required export `{name}`")));
    };
    let ComponentItem::ComponentFunc(func) = export.ty else {
        return Err(incompatible(format!("export `{name}` is not a function")));
    };
    check_scalar(&func, name)?;
    Ok(func.params().map(|(_, ty)| ty).collect())
}

fn check_scalar(func: &ComponentFunc, name: &str) -> HostResult<()> {
    if func.async_() {
        return Err(incompatible("async exports unsupported"));
    }
    if !func.results().eq([Type::U32]) {
        return Err(incompatible(format!(
            "export `{name}` must return scalar u32"
        )));
    }
    Ok(())
}

fn incompatible(message: impl Into<String>) -> HostError {
    HostError::new(FaultCode::Incompatible, message)
}

fn is_u8(ty: &Type) -> bool {
    *ty == Type::U8
}

fn is_list(ty: &Type, element: fn(&Type) -> bool) -> bool {
    matches!(ty, Type::List(list) if element(&list.ty()))
}

/// A named field and the check its type must pass.
type FieldCheck<'a> = (&'a str, fn(&Type) -> bool);

/// `ty` is a record with exactly these fields, in order.
fn is_record(ty: &Type, fields: &[FieldCheck<'_>]) -> bool {
    let Type::Record(record) = ty else {
        return false;
    };
    record.fields().len() == fields.len()
        && record
            .fields()
            .zip(fields)
            .all(|(field, (name, check))| field.name == *name && check(&field.ty))
}

fn is_coord(ty: &Type) -> bool {
    let s32: fn(&Type) -> bool = |t| *t == Type::S32;
    is_record(ty, &[("x", s32), ("y", s32), ("z", s32)])
}

fn is_instance(ty: &Type) -> bool {
    is_record(
        ty,
        &[
            ("entity", |t| *t == Type::U64),
            ("species", |t| *t == Type::U32),
            ("appearance", |t| *t == Type::U32),
            ("position", is_coord),
            ("state", |t| is_list(t, is_u8)),
        ],
    )
}

fn is_input_event(ty: &Type) -> bool {
    is_record(
        ty,
        &[
            ("kind", |t| *t == Type::U32),
            ("value", |t| *t == Type::S32),
            (
                "position",
                |t| matches!(t, Type::Option(o) if is_coord(&o.ty())),
            ),
        ],
    )
}
