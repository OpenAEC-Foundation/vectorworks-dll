//! Node layouts of the base schemas before 13006.
//!
//! Data named `SCH_<modeller>_<schema>` (three parts) does not say how its nodes are laid out:
//! the last part names the schema that does. Schemas 9008 and 12006 differ from base schema
//! 13006 in a few node types. The differences were measured on the 2108 bodies of a set of
//! MicroStation V8 files (730 different ones), which all parse to their terminator with these
//! layouts. Not seen in 9008, and so assumed: the counts of NURBS_CURVE as shorts, as those of
//! NURBS_SURF are.

use crate::parse::FieldDef;
use crate::schema;

/// The base schema that lays out the nodes of XT data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Base {
    S9008,
    S12006,
    S13006,
}

impl Base {
    /// The schema a name ends in. Schemas that were not seen are read as the nearest one below
    /// 13006 that was: 9xxx and earlier as 9008, 10xxx to 12xxx as 12006.
    pub fn of(schema_name: &str) -> Base {
        match schema_name.rsplit('_').next().and_then(|n| n.parse::<u32>().ok()) {
            Some(..=9_999) => Base::S9008,
            Some(10_000..=12_999) => Base::S12006,
            _ => Base::S13006,
        }
    }
}

/// The name and the fields of node type `code` in schema `base`.
pub fn layout(base: Base, code: u16) -> Option<(&'static str, Vec<FieldDef>)> {
    // the two forms of a helix, of a curve and of a surface, have each other's code
    let printed = match code {
        163 if base < Base::S13006 => 184,
        184 if base < Base::S13006 => 163,
        c => c,
    };
    let (name, fields) = schema::base(printed)?;
    let mut fields: Vec<FieldDef> = fields.iter().map(|&(name, kind, count)| FieldDef { name: name.into(), kind, count }).collect();
    if base == Base::S13006 {
        return Some((name, fields));
    }
    let without = |fields: &mut Vec<FieldDef>, names: &[&str]| fields.retain(|f| !names.contains(&f.name.as_str()));
    match code {
        // BODY
        12 => without(&mut fields, &["index_map_offset", "index_map", "node_id_index_map", "schema_embedding_map"]),
        // LIST
        70 => fields.extend([("finger_block", b'p'), ("finger_index", b'd'), ("notransmit", b'l')].map(|(name, kind)| FieldDef { name: name.into(), kind, count: 1 })),
        // ATTRIB_DEF
        80 => without(&mut fields, &["field_names"]),
        _ => {}
    }
    if base == Base::S9008 {
        let mut short = |names: &[&str]| fields.iter_mut().filter(|f| names.contains(&f.name.as_str())).for_each(|f| f.kind = b'n');
        match code {
            // CHART, NURBS_SURF, NURBS_CURVE
            40 => short(&["Chart_count"]),
            126 => short(&["n_u_vertices", "n_v_vertices", "n_u_knots", "n_v_knots"]),
            136 => short(&["n_vertices", "n_knots"]),
            // BODY, FIN
            12 => without(&mut fields, &["nom_geom_state"]),
            17 => without(&mut fields, &["attributes_groups"]),
            // ATTRIB_DEF
            80 => fields.iter_mut().filter(|f| f.name == "legal_owners").for_each(|f| f.count = 13),
            _ => {}
        }
    }
    Some((name, fields))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(base: Base, code: u16) -> String {
        layout(base, code).unwrap().1.iter().map(|f| if f.count == 1 { (f.kind as char).to_string() } else { format!("{}{}", f.kind as char, f.count) }).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_name_says_which_schema() {
        let names = ["SCH_900000_9008", "SCH_901297_9008", "SCH_1200000_12006", "SCH_1300000_13006", "SCH_3801180_38101_13006", "odd"];
        assert_eq!(names.map(Base::of), [Base::S9008, Base::S9008, Base::S12006, Base::S13006, Base::S13006, Base::S13006]);
    }

    #[test]
    fn older_layouts() {
        assert_eq!(letters(Base::S12006, 12), "d p p p p p p f f p p p u p u u p p p p p p p");
        assert_eq!(letters(Base::S9008, 12), "d p p p p p p f f p p p u p u p p p p p p p");
        assert_eq!(letters(Base::S12006, 17), letters(Base::S13006, 17));
        assert_eq!(letters(Base::S9008, 17), "p p p p p p p p c");
        assert_eq!(letters(Base::S9008, 40), "f f n f f f2 h0");
        assert_eq!(letters(Base::S9008, 70), "d p p p d d d d p p d l");
        assert_eq!(letters(Base::S12006, 80), "p p d u8 l14 u0");
        assert_eq!(letters(Base::S9008, 80), "p p d u8 l13 u0");
        assert_eq!(letters(Base::S9008, 126), "l l n n n n u u n n l l l u n p p p p p");
        assert_eq!(letters(Base::S12006, 163), "v v c i f f f");
        assert_eq!(letters(Base::S12006, 184), "v v v c i f f");
        // the others are those of 13006
        assert_eq!(letters(Base::S9008, 29), letters(Base::S13006, 29));
        assert!(layout(Base::S9008, 9999).is_none());
    }
}
