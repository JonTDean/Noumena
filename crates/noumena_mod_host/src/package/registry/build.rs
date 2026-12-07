use super::{
    Entry, Registry, Value,
    data::{DeclaredKind as Kind, Record, invalid},
};
use crate::package::{Package, PackageError};
use noumena_mod_sdk::{
    ComponentId, SpeciesId,
    schema::{DefinitionKind, SpeciesDefinition},
};
use std::{collections::BTreeMap, mem::discriminant};

struct Declaration<'a> {
    owner: &'a Package,
    record: Record,
}

type Bindings<'a> = BTreeMap<&'a str, (u32, &'a Declaration<'a>)>;

impl Registry {
    pub(in crate::package) fn build(
        packages: &BTreeMap<String, Package>,
        records: BTreeMap<String, BTreeMap<String, Record>>,
        saved_names: &[String],
    ) -> Result<Self, PackageError> {
        let mut all = BTreeMap::new();
        for (owner, records) in records {
            let owner = &packages[&owner];
            all.extend(
                records
                    .into_iter()
                    .map(|(id, record)| (id, Declaration { owner, record })),
            );
        }
        let replacements = replacements(&all)?;
        let mut bindings = BTreeMap::new();
        let mut roots = Vec::new();
        let mut roots_by_name: BTreeMap<_, _> = all
            .iter()
            .filter(|(_, decl)| decl.record.replaces.is_none())
            .collect();
        let mut ordered = Vec::with_capacity(roots_by_name.len());
        for name in saved_names {
            let entry = roots_by_name
                .remove_entry(name)
                .ok_or_else(|| invalid(name, "missing or duplicate saved definition"))?;
            ordered.push(entry);
        }
        ordered.extend(roots_by_name);
        for (name, decl) in ordered {
            let id = u32::try_from(roots.len())
                .map_err(|_| PackageError::Limit("registry definition IDs".into()))?;
            let mut chain = vec![name.as_str()];
            let mut effective = decl;
            while let Some(&next) = replacements.get(chain.last().expect("original definition")) {
                chain.push(next);
                effective = &all[next];
            }
            for alias in chain {
                bindings.insert(alias, (id, effective));
            }
            roots.push((id, name, effective));
        }
        // Validate species references even when or if their declaration is overridden.
        for (name, decl) in &all {
            if matches!(decl.record.kind, Kind::Species { .. }) {
                value(bindings[name.as_str()].0, decl, &bindings)?;
            }
        }
        let mut by_name = BTreeMap::new();
        let mut entries = Vec::with_capacity(roots.len());
        for (id, name, decl) in roots {
            by_name.insert(name.clone(), id);
            entries.push(Entry {
                name: name.clone(),
                provider: decl.owner.manifest().id.clone(),
                value: value(id, decl, &bindings)?,
            });
        }
        let mut public_ids = vec![0; entries.len()];
        for (rank, id) in by_name.values().enumerate() {
            public_ids[*id as usize] = rank as u32;
        }
        Ok(Self {
            by_name,
            entries,
            public_ids,
        })
    }
}

fn replacements<'a>(
    all: &'a BTreeMap<String, Declaration<'_>>,
) -> Result<BTreeMap<&'a str, &'a str>, PackageError> {
    let mut result = BTreeMap::new();
    for (name, decl) in all {
        let Some(target) = decl.record.replaces.as_deref() else {
            continue;
        };
        let previous = all
            .get(target)
            .ok_or_else(|| invalid(name, &format!("unknown override target {target}")))?;
        let owner = &previous.owner.manifest().id;
        if !decl.owner.manifest().dependencies.contains_key(owner) {
            return Err(invalid(
                name,
                &format!("override requires dependency on {owner}"),
            ));
        }
        if discriminant(&decl.record.kind) != discriminant(&previous.record.kind) {
            return Err(invalid(name, &format!("kind differs from {target}")));
        }
        if result.insert(target, name.as_str()).is_some() {
            return Err(invalid(target, "multiple overrides"));
        }
    }
    Ok(result)
}

fn value(id: u32, decl: &Declaration<'_>, bindings: &Bindings<'_>) -> Result<Value, PackageError> {
    let kind = match &decl.record.kind {
        Kind::Material { material } => return Ok(Value::Material(material.clone())),
        Kind::Ecology { config } => return Ok(Value::Ecology(config.clone())),
        Kind::Appearance { asset } => return Ok(Value::Appearance(asset.clone())),
        Kind::UiExtension { extension } => return Ok(Value::UiExtension(extension.clone())),
        Kind::Component { schema } => DefinitionKind::Component(schema.schema()),
        Kind::Species {
            component,
            appearance,
            profile,
        } => {
            let Some(&(
                cid,
                Declaration {
                    record:
                        Record {
                            kind: Kind::Component { schema },
                            ..
                        },
                    ..
                },
            )) = bindings.get(component.as_str())
            else {
                return Err(invalid(
                    &decl.record.id,
                    &format!("unknown species component {component}"),
                ));
            };
            let Some(&(
                appearance,
                Declaration {
                    record:
                        Record {
                            kind: Kind::Appearance { .. },
                            ..
                        },
                    ..
                },
            )) = bindings.get(appearance.as_str())
            else {
                return Err(invalid(
                    &decl.record.id,
                    &format!("unknown species appearance {appearance}"),
                ));
            };
            DefinitionKind::Species(SpeciesDefinition {
                species: SpeciesId(id),
                component: ComponentId(cid),
                schema: schema.schema(),
                profile: profile.profile(),
                appearance,
            })
        }
        Kind::Event => DefinitionKind::Event,
    };
    Ok(Value::Public(kind))
}
