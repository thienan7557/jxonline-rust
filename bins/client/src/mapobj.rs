//! Interactive map objects (`Region_S` section 3) announced by the server in the `npcs` reply as
//! `obj <id> <x> <y> <template> <kind> <name>`; the client clicks them with `obj <id>`.

/// Walk until this close, then send `obj <id>`. The server refuses beyond 200 (`defMAX_EXEC_OBJ_SCRIPT_DISTANCE`).
pub const TRIGGER_DISTANCE: f32 = 120.0;

#[derive(Clone, Debug, PartialEq)]
pub struct NetObj {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub template: i32,
    pub name: String,
}

pub fn parse_obj_line(line: &str) -> Option<NetObj> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "obj" {
        return None;
    }
    let id = parts.next()?.parse().ok()?;
    let x = parts.next()?.parse().ok()?;
    let y = parts.next()?.parse().ok()?;
    let template = parts.next()?.parse().ok()?;
    let kind = parts.next()?;
    if !matches!(kind, "box" | "prop") {
        return None;
    }
    let name = parts.collect::<Vec<_>>().join(" ").replace('_', " ");
    Some(NetObj {
        id,
        x,
        y,
        template,
        name,
    })
}

/// Object under the cursor. `cursor` is in screen space (x, scene y / 2); the object stands at its foot point.
/// When several overlap, the nearest one to the cursor wins.
pub fn pick(objs: &[NetObj], cursor: (f32, f32)) -> Option<u32> {
    let mut best: Option<(u32, f32)> = None;
    for o in objs {
        let dx = (cursor.0 - o.x as f32).abs();
        let dy = cursor.1 - o.y as f32 * 0.5;
        if dx <= 32.0 && (-48.0..=16.0).contains(&dy) {
            let d2 = dx * dx + (dy + 16.0) * (dy + 16.0);
            if best.is_none_or(|(_, b)| d2 < b) {
                best = Some((o.id, d2));
            }
        }
    }
    best.map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_obj_lines() {
        let o = parse_obj_line("obj 7 57712 96746 303 prop 紫烟玉佩").expect("line");
        assert_eq!(
            o,
            NetObj {
                id: 7,
                x: 57712,
                y: 96746,
                template: 303,
                name: "紫烟玉佩".into()
            }
        );
        assert_eq!(parse_obj_line("obj 8 1 2 6 box a_b").expect("line").name, "a b");
        assert_eq!(
            parse_obj_line("obj 9 127376 167568 39 box Điểm_truyền_tống").expect("line").name,
            "Điểm truyền tống"
        );
        assert!(parse_obj_line("obj 8 1 2 6 other x").is_none(), "only Box/Prop are clickable");
        assert!(parse_obj_line("obj 8 1 2 6").is_none());
        assert!(parse_obj_line("obj x 1 2 6 box n").is_none());
        assert!(parse_obj_line("npc 8 1 2 6 box n").is_none());
    }

    #[test]
    fn picks_the_object_whose_box_holds_the_cursor() {
        let near = NetObj { id: 1, x: 1000, y: 2000, template: 303, name: String::new() };
        let far = NetObj { id: 2, x: 1200, y: 2000, template: 6, name: String::new() };
        let objs = [near, far];
        assert_eq!(pick(&objs, (1000.0, 1000.0 - 20.0)), Some(1));
        assert_eq!(pick(&objs, (1200.0 + 10.0, 1000.0 - 40.0)), Some(2));
        assert_eq!(pick(&objs, (1000.0, 1000.0 + 40.0)), None, "below the foot is the ground");
        assert_eq!(pick(&objs, (1100.0, 1000.0 - 20.0)), None, "between the two");
        assert_eq!(pick(&[], (0.0, 0.0)), None);
        let overlapping = [
            NetObj { id: 3, x: 1000, y: 2000, template: 1, name: String::new() },
            NetObj { id: 4, x: 1010, y: 2000, template: 1, name: String::new() },
        ];
        assert_eq!(pick(&overlapping, (1012.0, 1000.0 - 16.0)), Some(4));
    }
}
