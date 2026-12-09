//! Classroom mentoring instruction and colony research trees with cycle validation (`T15`).

use super::PeopleState;
use noumena_mod_sdk::schema::settlement::{ColonyId, RuleError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResearchProjectData {
    pub definition: String,
    pub prerequisites: Vec<String>,
    pub work_required: u32,
    pub work_done: u32,
    pub material_def: String,
    pub material_required: u32,
    pub material_spent: u32,
    pub unlocks: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ResearchData {
    pub colony: u64,
    pub unlocked: Vec<String>,
    pub selected: Option<String>,
    pub projects: BTreeMap<String, ResearchProjectData>,
    pub unlock_notices: Vec<String>,
    pub revision: u64,
}

impl ResearchData {
    /// Base colony research tree (validated acyclic at admission).
    #[must_use]
    pub fn base_tree(colony: ColonyId) -> Self {
        let mut projects = BTreeMap::new();
        projects.insert(
            "noumena.base:metallurgy".into(),
            ResearchProjectData {
                definition: "noumena.base:metallurgy".into(),
                prerequisites: Vec::new(),
                work_required: 120,
                work_done: 0,
                material_def: "noumena.base:ore".into(),
                material_required: 5,
                material_spent: 0,
                unlocks: vec![
                    "noumena.base:ingot".into(),
                    "noumena.base:metal_tool".into(),
                ],
            },
        );
        projects.insert(
            "noumena.base:mechanization".into(),
            ResearchProjectData {
                definition: "noumena.base:mechanization".into(),
                prerequisites: vec!["noumena.base:metallurgy".into()],
                work_required: 240,
                work_done: 0,
                material_def: "noumena.base:ingot".into(),
                material_required: 5,
                material_spent: 0,
                unlocks: vec!["noumena.base:assembler".into(), "noumena.base:rail".into()],
            },
        );
        Self {
            colony: colony.0,
            unlocked: Vec::new(),
            selected: None,
            projects,
            unlock_notices: Vec::new(),
            revision: 1,
        }
    }

    /// Rejects missing prerequisites and dependency cycles before admitting a research tree (`S06`).
    pub fn validate_graph(&self) -> Result<(), RuleError> {
        for p in self.projects.values() {
            for pre in &p.prerequisites {
                if !self.projects.contains_key(pre) {
                    return Err(RuleError::InvalidDefinition);
                }
            }
        }
        // DFS 3-color cycle detection.
        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        fn dfs<'a>(
            node: &'a str,
            projects: &'a BTreeMap<String, ResearchProjectData>,
            state: &mut BTreeMap<&'a str, u8>,
        ) -> bool {
            match state.get(node).copied().unwrap_or(0) {
                1 => return true, // cycle
                2 => return false,
                _ => {}
            }
            state.insert(node, 1);
            if let Some(p) = projects.get(node) {
                for pre in &p.prerequisites {
                    if dfs(pre, projects, state) {
                        return true;
                    }
                }
            }
            state.insert(node, 2);
            false
        }
        for key in self.projects.keys() {
            if dfs(key, &self.projects, &mut state) {
                return Err(RuleError::InvalidDefinition);
            }
        }
        Ok(())
    }

    pub fn select_project(&mut self, project_def: &str) -> Result<(), RuleError> {
        let p = self
            .projects
            .get(project_def)
            .ok_or(RuleError::InvalidDefinition)?;
        for pre in &p.prerequisites {
            if !self.unlocked.contains(pre) {
                return Err(RuleError::NoAccess);
            }
        }
        self.selected = Some(project_def.to_owned());
        self.revision += 1;
        Ok(())
    }

    /// Advances the selected project; unlocks each project & its outputs exactly once (`S06`).
    pub fn step_research(&mut self, work: u32, materials_supplied: u32) -> Result<bool, RuleError> {
        let Some(sel) = self.selected.clone() else {
            return Ok(false);
        };
        if self.unlocked.contains(&sel) {
            return Ok(false);
        }
        let p = self
            .projects
            .get_mut(&sel)
            .ok_or(RuleError::InvalidDefinition)?;
        p.material_spent = p
            .material_spent
            .saturating_add(materials_supplied)
            .min(p.material_required);
        if p.material_spent < p.material_required {
            return Ok(false);
        }
        p.work_done = p.work_done.saturating_add(work).min(p.work_required);
        self.revision += 1;
        if p.work_done >= p.work_required {
            let unlocks = p.unlocks.clone();
            let mut set: BTreeSet<String> = self.unlocked.iter().cloned().collect();
            set.insert(sel.clone());
            for u in unlocks {
                set.insert(u);
            }
            self.unlocked = set.into_iter().collect();
            self.unlock_notices.push(sel);
            self.selected = None;
            return Ok(true);
        }
        Ok(false)
    }
}

impl PeopleState {
    /// Runs one mentoring session; fails if mentor is absent/incapacitated or classroom blocked (`S06`).
    pub fn step_mentoring(
        &mut self,
        mentor: u64,
        student: u64,
        skill_def: &str,
        classroom_accessible: bool,
        xp_gain: u32,
    ) -> Result<(u8, u32), RuleError> {
        if !classroom_accessible {
            return Err(RuleError::NoAccess);
        }
        let m = self.pawns.get(&mentor).ok_or(RuleError::NotFound)?;
        let s = self.pawns.get(&student).ok_or(RuleError::NotFound)?;
        let m_incap = self
            .health
            .get(&mentor)
            .is_some_and(super::HealthData::is_incapacitated);
        if !m.alive || !s.alive || m_incap {
            return Err(RuleError::Incapacitated);
        }
        let entry = self
            .skills
            .entry(student)
            .or_default()
            .entry(skill_def.to_owned())
            .or_insert((1, 0));
        entry.1 = entry.1.saturating_add(xp_gain);
        while entry.1 >= 100 && entry.0 < 20 {
            entry.1 -= 100;
            entry.0 += 1;
        }
        Ok(*entry)
    }
}
