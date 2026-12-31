use mesh_loader::collada::from_str;

// https://github.com/openrr/mesh-loader/issues/61
#[test]
fn issue61() {
    let cube = r##"<?xml version="1.0" encoding="utf-8"?>
    <COLLADA xmlns="http://www.collada.org/2005/11/COLLADASchema" version="1.4.1" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <asset>
        <contributor>
        <author>Blender User</author>
        <authoring_tool>Blender 2.79.0 commit date:2018-03-22, commit time:14:10, hash:f4dc9f9d68b</authoring_tool>
        </contributor>
        <created>2018-11-19T22:54:36</created>
        <modified>2018-11-19T22:54:36</modified>
        <unit name="meter" meter="1"/>
        <up_axis>Z_UP</up_axis>
    </asset>
    <library_images/>
    <library_effects>
        <effect id="Material-effect">
        <profile_COMMON>
            <technique sid="common">
            <phong>
                <emission>
                <color sid="emission">0 0 0 1</color>
                </emission>
                <ambient>
                <color sid="ambient">0 0 0 1</color>
                </ambient>
                <diffuse>
                <color sid="diffuse">0.64 0.64 0.64 1</color>
                </diffuse>
                <specular>
                <color sid="specular">0.5 0.5 0.5 1</color>
                </specular>
                <shininess>
                <float sid="shininess">50</float>
                </shininess>
                <index_of_refraction>
                <float sid="index_of_refraction">1</float>
                </index_of_refraction>
            </phong>
            </technique>
        </profile_COMMON>
        </effect>
    </library_effects>
    <library_materials>
        <material id="Material-material" name="Material">
        <instance_effect url="#Material-effect"/>
        </material>
    </library_materials>
    <library_geometries>
        <geometry id="Cube_001-mesh" name="Cube.001">
        <mesh>
            <source id="Cube_001-mesh-positions">
            <float_array id="Cube_001-mesh-positions-array" count="24">-0.5 -0.5 -0.5 -0.5 -0.5 0.5 -0.5 0.5 -0.5 -0.5 0.5 0.5 0.5 -0.5 -0.5 0.5 -0.5 0.5 0.5 0.5 -0.5 0.5 0.5 0.5</float_array>
            <technique_common>
                <accessor source="#Cube_001-mesh-positions-array" count="8" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <source id="Cube_001-mesh-normals">
            <float_array id="Cube_001-mesh-normals-array" count="18">-1 0 0 0 1 0 1 0 0 0 -1 0 0 0 -1 0 0 1</float_array>
            <technique_common>
                <accessor source="#Cube_001-mesh-normals-array" count="6" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <vertices id="Cube_001-mesh-vertices">
            <input semantic="POSITION" source="#Cube_001-mesh-positions"/>
            </vertices>
            <triangles material="Material-material" count="12">
            <input semantic="VERTEX" source="#Cube_001-mesh-vertices" offset="0"/>
            <input semantic="NORMAL" source="#Cube_001-mesh-normals" offset="1"/>
            <p>1 0 2 0 0 0 3 1 6 1 2 1 7 2 4 2 6 2 5 3 0 3 4 3 6 4 0 4 2 4 3 5 5 5 7 5 1 0 3 0 2 0 3 1 7 1 6 1 7 2 5 2 4 2 5 3 1 3 0 3 6 4 4 4 0 4 3 5 1 5 5 5</p>
            </triangles>
        </mesh>
        </geometry>
    </library_geometries>
    <library_controllers/>
    <library_visual_scenes>
        <visual_scene id="Scene" name="Scene">
        <node id="Cube" name="Cube" type="NODE">
            <matrix sid="transform">1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1</matrix>
            <instance_geometry url="#Cube_001-mesh" name="Cube">
            <bind_material>
                <technique_common>
                <instance_material symbol="Material-material" target="#Material-material"/>
                </technique_common>
            </bind_material>
            </instance_geometry>
        </node>
        </visual_scene>
    </library_visual_scenes>
    <scene>
        <instance_visual_scene url="#Scene"/>
    </scene>
    </COLLADA>"##;

    let scene = from_str(cube).unwrap();
    assert_eq!(scene.materials[0].name, "Material");
}

// https://github.com/openrr/mesh-loader/issues/62
#[test]
fn issue62() {
    let cube = r##"<?xml version="1.0" encoding="utf-8"?>
    <COLLADA xmlns="http://www.collada.org/2005/11/COLLADASchema" version="1.4.1" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <asset>
        <contributor>
        <author>Blender User</author>
        <authoring_tool>Blender 2.79.0 commit date:2018-03-22, commit time:14:10, hash:f4dc9f9d68b</authoring_tool>
        </contributor>
        <created>2018-11-19T22:54:36</created>
        <modified>2018-11-19T22:54:36</modified>
        <unit name="meter" meter="1"/>
        <up_axis>Z_UP</up_axis>
    </asset>
    <library_images/>
    <library_effects>
        <effect id="Material-effect">
        <profile_COMMON>
            <technique sid="common">
            <phong>
                <emission>
                <color sid="emission">0 0 0 1</color>
                </emission>
                <ambient>
                <color sid="ambient">0 0 0 1</color>
                </ambient>
                <diffuse>
                <color sid="diffuse">0.64 0.64 0.64 1</color>
                </diffuse>
                <specular>
                <color sid="specular">0.5 0.5 0.5 1</color>
                </specular>
                <shininess>
                <float sid="shininess">50</float>
                </shininess>
                <index_of_refraction>
                <float sid="index_of_refraction">1</float>
                </index_of_refraction>
            </phong>
            </technique>
        </profile_COMMON>
        </effect>
        <effect id="Material_002-effect">
        <profile_COMMON>
            <technique sid="common">
            <phong>
                <emission>
                <color sid="emission">0 0 0 1</color>
                </emission>
                <ambient>
                <color sid="ambient">0.5 0.5 0.5 1</color>
                </ambient>
                <diffuse>
                <color sid="diffuse">0 0 0 1</color>
                </diffuse>
                <specular>
                <color sid="specular">0.125 0.125 0.125 1</color>
                </specular>
                <shininess>
                <float sid="shininess">50</float>
                </shininess>
                <index_of_refraction>
                <float sid="index_of_refraction">1</float>
                </index_of_refraction>
            </phong>
            </technique>
        </profile_COMMON>
        </effect>
    </library_effects>
    <library_materials>
        <material id="Material-material" name="Material">
            <instance_effect url="#Material-effect"/>
        </material>
        <material id="Material_002-material" name="Material_002">
            <instance_effect url="#Material_002-effect"/>
        </material>
    </library_materials>
    <library_geometries>
        <geometry id="Cube_001-mesh" name="Cube.001">
        <mesh>
            <source id="Cube_001-mesh-positions">
            <float_array id="Cube_001-mesh-positions-array" count="24">-0.5 -0.5 -0.5 -0.5 -0.5 0.5 -0.5 0.5 -0.5 -0.5 0.5 0.5 0.5 -0.5 -0.5 0.5 -0.5 0.5 0.5 0.5 -0.5 0.5 0.5 0.5</float_array>
            <technique_common>
                <accessor source="#Cube_001-mesh-positions-array" count="8" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <source id="Cube_001-mesh-normals">
            <float_array id="Cube_001-mesh-normals-array" count="18">-1 0 0 0 1 0 1 0 0 0 -1 0 0 0 -1 0 0 1</float_array>
            <technique_common>
                <accessor source="#Cube_001-mesh-normals-array" count="6" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <vertices id="Cube_001-mesh-vertices">
            <input semantic="POSITION" source="#Cube_001-mesh-positions"/>
            </vertices>
            <triangles material="Material-material" count="12">
            <input semantic="VERTEX" source="#Cube_001-mesh-vertices" offset="0"/>
            <input semantic="NORMAL" source="#Cube_001-mesh-normals" offset="1"/>
            <p>1 0 2 0 0 0 3 1 6 1 2 1 7 2 4 2 6 2 5 3 0 3 4 3 6 4 0 4 2 4 3 5 5 5 7 5 1 0 3 0 2 0 3 1 7 1 6 1 7 2 5 2 4 2 5 3 1 3 0 3 6 4 4 4 0 4 3 5 1 5 5 5</p>
            </triangles>
        </mesh>
        </geometry>
        <geometry id="Cube_002-mesh" name="Cube.002">
        <mesh>
            <source id="Cube_002-mesh-positions">
            <float_array id="Cube_002-mesh-positions-array" count="24">-0.5 -0.5 -0.5 -0.5 -0.5 0.5 -0.5 0.5 -0.5 -0.5 0.5 0.5 0.5 -0.5 -0.5 0.5 -0.5 0.5 0.5 0.5 -0.5 0.5 0.5 0.5</float_array>
            <technique_common>
                <accessor source="#Cube_002-mesh-positions-array" count="8" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <source id="Cube_002-mesh-normals">
            <float_array id="Cube_002-mesh-normals-array" count="18">-1 0 0 0 1 0 1 0 0 0 -1 0 0 0 -1 0 0 1</float_array>
            <technique_common>
                <accessor source="#Cube_002-mesh-normals-array" count="6" stride="3">
                <param name="X" type="float"/>
                <param name="Y" type="float"/>
                <param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <vertices id="Cube_002-mesh-vertices">
            <input semantic="POSITION" source="#Cube_002-mesh-positions"/>
            </vertices>
            <triangles material="Material_002-material" count="12">
            <input semantic="VERTEX" source="#Cube_002-mesh-vertices" offset="0"/>
            <input semantic="NORMAL" source="#Cube_002-mesh-normals" offset="1"/>
            <p>1 0 2 0 0 0 3 1 6 1 2 1 7 2 4 2 6 2 5 3 0 3 4 3 6 4 0 4 2 4 3 5 5 5 7 5 1 0 3 0 2 0 3 1 7 1 6 1 7 2 5 2 4 2 5 3 1 3 0 3 6 4 4 4 0 4 3 5 1 5 5 5</p>
            </triangles>
        </mesh>
        </geometry>
    </library_geometries>
    <library_controllers/>
    <library_visual_scenes>
        <visual_scene id="Scene" name="Scene">
        <node id="Cube" name="Cube" type="NODE">
            <matrix sid="transform">1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1</matrix>
            <instance_geometry url="#Cube_001-mesh" name="Cube">
                <bind_material>
                    <technique_common>
                        <instance_material symbol="Material-material" target="#Material-material"/>
                        <instance_material symbol="Material_002-material" target="#Material_002-material"/>
                    </technique_common>
                </bind_material>
            </instance_geometry>
        </node>
        </visual_scene>
    </library_visual_scenes>
    <scene>
        <instance_visual_scene url="#Scene"/>
    </scene>
    </COLLADA>
    "##;

    let scene = from_str(cube).unwrap();
    println!(
        "mat : {:?} | len : {}",
        scene.materials,
        scene.materials.len()
    );
    assert_eq!(scene.meshes.len(), 2);
    assert_eq!(scene.meshes[0].name, "Cube_001-mesh");
    assert_eq!(scene.meshes[1].name, "Cube_002-mesh");
    assert_eq!(scene.materials.len(), 2);
    assert_eq!(scene.materials[0].name, "Material");
    assert_eq!(scene.materials[1].name, "Material_002");
}

/// Creates a document with a triangle `tri` ((0, 0, 0), (1, 0, 0), (0, 1, 0))
/// whose normal is (0, 0, 1).
fn triangle(unit: &str, libraries: &str, nodes: &str) -> String {
    format!(
        r##"<?xml version="1.0" encoding="utf-8"?>
    <COLLADA xmlns="http://www.collada.org/2005/11/COLLADASchema" version="1.4.1">
    <asset><unit name="unit" meter="{unit}"/><up_axis>Z_UP</up_axis></asset>
    <library_geometries>
        <geometry id="tri">
        <mesh>
            <source id="positions">
            <float_array id="positions-array" count="9">0 0 0 1 0 0 0 1 0</float_array>
            <technique_common>
                <accessor source="#positions-array" count="3" stride="3">
                <param name="X" type="float"/><param name="Y" type="float"/><param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <source id="normals">
            <float_array id="normals-array" count="3">0 0 1</float_array>
            <technique_common>
                <accessor source="#normals-array" count="1" stride="3">
                <param name="X" type="float"/><param name="Y" type="float"/><param name="Z" type="float"/>
                </accessor>
            </technique_common>
            </source>
            <vertices id="vertices"><input semantic="POSITION" source="#positions"/></vertices>
            <triangles material="mat" count="1">
            <input semantic="VERTEX" source="#vertices" offset="0"/>
            <input semantic="NORMAL" source="#normals" offset="1"/>
            <p>0 0 1 0 2 0</p>
            </triangles>
        </mesh>
        </geometry>
    </library_geometries>
    {libraries}
    <library_visual_scenes><visual_scene id="scene">{nodes}</visual_scene></library_visual_scenes>
    <scene><instance_visual_scene url="#scene"/></scene>
    </COLLADA>"##
    )
}

const TRI: &str = r##"<instance_geometry url="#tri"/>"##;

#[track_caller]
fn assert_near(actual: &[[f32; 3]], expected: &[[f32; 3]]) {
    assert_eq!(actual.len(), expected.len());
    for (a, e) in actual.iter().flatten().zip(expected.iter().flatten()) {
        assert!((a - e).abs() < 1e-6, "{actual:?} != {expected:?}");
    }
}

#[test]
fn nested_node_transform() {
    let nodes = format!(
        "<node><rotate>0 0 1 90</rotate><node><translate>5 0 0</translate>{TRI}</node></node>"
    );
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    assert_near(
        &scene.meshes[0].vertices,
        &[[0., 5., 0.], [0., 6., 0.], [-1., 5., 0.]],
    );
}

#[test]
fn unit_scales_node_translation() {
    let nodes = format!("<node><translate>1000 0 0</translate>{TRI}</node>");
    let scene = from_str(&triangle("0.001", "", &nodes)).unwrap();
    assert_near(
        &scene.meshes[0].vertices,
        &[[1., 0., 0.], [1.001, 0., 0.], [1., 0.001, 0.]],
    );
}

#[test]
fn small_node_transform() {
    let nodes = format!("<node><translate>0.009 0 0</translate>{TRI}</node>");
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    assert_near(
        &scene.meshes[0].vertices,
        &[[0.009, 0., 0.], [1.009, 0., 0.], [0.009, 1., 0.]],
    );
}

#[test]
fn rotated_normal() {
    let nodes = format!("<node><rotate>1 0 0 90</rotate>{TRI}</node>");
    let scene = from_str(&triangle("0.001", "", &nodes)).unwrap();
    assert_near(&scene.meshes[0].normals, &[[0., -1., 0.]; 3]);
}

#[test]
fn non_uniformly_scaled_normal() {
    // The triangle's plane is x = z after the rotation, and x = 2z after the scale.
    let nodes =
        format!("<node><scale>2 1 1</scale><node><rotate>0 1 0 -45</rotate>{TRI}</node></node>");
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    let (x, z) = (-1. / 5_f32.sqrt(), 2. / 5_f32.sqrt());
    assert_near(&scene.meshes[0].normals, &[[x, 0., z]; 3]);
}

#[test]
fn degenerate_scale_normal() {
    for scale in ["1 1 0", "1 0 0", "0 0 0"] {
        let nodes = format!("<node><scale>{scale}</scale>{TRI}</node>");
        let scene = from_str(&triangle("1", "", &nodes)).unwrap();
        assert_near(&scene.meshes[0].normals, &[[0., 0., 1.]; 3]);
    }
}

#[test]
fn mirrored_node() {
    let nodes = format!("<node><scale>-1 1 1</scale>{TRI}</node>");
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    let mesh = &scene.meshes[0];
    // Vertices are swapped to keep the front face on the side of the normal.
    assert_eq!(mesh.faces, [[0, 1, 2]]);
    assert_near(&mesh.vertices, &[[0., 0., 0.], [0., 1., 0.], [-1., 0., 0.]]);
    assert_near(&mesh.normals, &[[0., 0., 1.]; 3]);
}

#[test]
fn deeply_nested_nodes() {
    const DEPTH: usize = 100_000;
    let nodes = format!("{}{TRI}{}", "<node>".repeat(DEPTH), "</node>".repeat(DEPTH));
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    assert_eq!(scene.meshes.len(), 1);
}

fn bind_material(target: &str) -> String {
    format!(
        r##"<instance_geometry url="#tri"><bind_material><technique_common>
        <instance_material symbol="mat" target="#{target}"/>
        </technique_common></bind_material></instance_geometry>"##
    )
}

const MATERIALS: &str = r##"
    <library_effects><effect id="effect"><profile_COMMON><technique sid="common">
        <lambert><diffuse><color>1 0 0 1</color></diffuse></lambert>
    </technique></profile_COMMON></effect></library_effects>
    <library_materials>
        <material id="m1" name="first"><instance_effect url="#effect"/></material>
        <material id="m2" name="second"><instance_effect url="#effect"/></material>
    </library_materials>"##;

#[test]
fn multiple_instances() {
    let nodes = format!(
        "<node>{}</node><node><translate>5 0 0</translate>{}</node>",
        bind_material("m1"),
        bind_material("m2"),
    );
    let scene = from_str(&triangle("1", MATERIALS, &nodes)).unwrap();
    assert_eq!(scene.meshes.len(), 2);
    assert_eq!(scene.materials.len(), 2);
    assert_eq!(scene.meshes[0].name, "tri");
    assert_eq!(scene.meshes[1].name, "tri");
    assert_eq!(scene.materials[0].name, "first");
    assert_eq!(scene.materials[1].name, "second");
    assert_near(
        &scene.meshes[0].vertices,
        &[[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
    );
    assert_near(
        &scene.meshes[1].vertices,
        &[[5., 0., 0.], [6., 0., 0.], [5., 1., 0.]],
    );
}

#[test]
fn unbound_instance() {
    let nodes = format!("<node>{}</node><node>{TRI}</node>", bind_material("m1"));
    let scene = from_str(&triangle("1", MATERIALS, &nodes)).unwrap();
    assert_eq!(scene.materials.len(), 2);
    assert_eq!(scene.materials[0].name, "first");
    assert_eq!(scene.materials[1].name, "");
    assert_eq!(scene.materials[1].color.diffuse, None);
}

#[test]
fn geometry_used_by_multiple_scenes() {
    let other = format!(
        r#"<library_visual_scenes><visual_scene id="other">
        <node><translate>5 0 0</translate>{TRI}</node>
        </visual_scene></library_visual_scenes>"#
    );
    let nodes = format!("<node><translate>1 0 0</translate>{TRI}</node>");
    let doc = triangle("1", "", &nodes).replace("<scene>", &format!("{other}<scene>"));
    let scene = from_str(&doc).unwrap();
    assert_eq!(scene.meshes.len(), 1);
    assert_near(
        &scene.meshes[0].vertices,
        &[[1., 0., 0.], [2., 0., 0.], [1., 1., 0.]],
    );
}

#[test]
fn too_many_copies() {
    const TRIANGLES: usize = 10_000;
    let nodes = format!("<node>{}</node>", TRI.repeat(10_000));
    let doc = triangle("1", "", &nodes)
        .replace(
            r#"material="mat" count="1""#,
            &format!(r#"count="{TRIANGLES}""#),
        )
        .replace("0 0 1 0 2 0", &"0 0 1 0 2 0 ".repeat(TRIANGLES));
    let e = from_str(&doc).unwrap_err();
    assert!(e.to_string().contains("too many"), "{e}");
}

fn library_nodes(nodes: &str) -> String {
    format!("<library_nodes>{nodes}</library_nodes>")
}

#[test]
fn instance_node() {
    let libraries = library_nodes(&format!(
        r#"<node id="part"><translate>5 0 0</translate>{TRI}<node><translate>0 0 1</translate>{TRI}</node></node>
        <node id="unused">{TRI}</node>"#
    ));
    let nodes = r##"<node><rotate>0 0 1 90</rotate><instance_node url="#part"/></node>
        <node><instance_node url="#part"/></node>"##;
    let scene = from_str(&triangle("1", &libraries, nodes)).unwrap();
    assert_eq!(scene.meshes.len(), 4);
    assert_eq!(scene.materials.len(), 4);
    let first_vertices: Vec<_> = scene.meshes.iter().map(|m| m.vertices[0]).collect();
    assert_near(
        &first_vertices,
        &[[0., 5., 0.], [0., 5., 1.], [5., 0., 0.], [5., 0., 1.]],
    );
}

#[test]
fn instance_node_in_visual_scene() {
    let nodes = format!(
        r##"<node id="part">{TRI}</node>
        <node><translate>5 0 0</translate><instance_node url="#part"/></node>"##
    );
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    let first_vertices: Vec<_> = scene.meshes.iter().map(|m| m.vertices[0]).collect();
    assert_near(&first_vertices, &[[0., 0., 0.], [5., 0., 0.]]);
}

#[test]
fn unresolvable_instance_node() {
    let nodes =
        format!(r##"<node>{TRI}<instance_node url="#a"/><instance_node url="b.dae#b"/></node>"##);
    let scene = from_str(&triangle("1", "", &nodes)).unwrap();
    assert_eq!(scene.meshes.len(), 1);
}

#[test]
fn recursive_instance_node() {
    let libraries = library_nodes(
        r##"<node id="a"><instance_node url="#b"/></node>
        <node id="b"><node/><node><instance_node url="#a"/></node></node>"##,
    );
    for nodes in [
        r##"<node id="n"><instance_node url="#n"/></node>"##,
        r##"<node><instance_node url="#a"/></node>"##,
    ] {
        let e = from_str(&triangle("1", &libraries, nodes)).unwrap_err();
        assert!(e.to_string().contains("too many"), "{e}");
    }
}

#[test]
fn recursive_instance_node_in_inactive_scene() {
    let other = r##"<library_visual_scenes><visual_scene id="other">
        <node id="n"><instance_node url="#n"/></node>
        </visual_scene></library_visual_scenes>"##;
    let doc = triangle("1", other, &format!("<node>{TRI}</node>"));
    assert_eq!(from_str(&doc).unwrap().meshes.len(), 1);
    // The first scene is used if there is no active one.
    let doc = doc
        .replace("<scene>", "<extra>")
        .replace("</scene>", "</extra>");
    let e = from_str(&doc).unwrap_err();
    assert!(e.to_string().contains("too many"), "{e}");
}

#[test]
fn exponential_instance_node() {
    use std::fmt::Write as _;

    let mut nodes = String::from(r#"<node id="n0"/>"#);
    for i in 1..64 {
        let url = format!(r##"<instance_node url="#n{}"/>"##, i - 1);
        write!(nodes, r#"<node id="n{i}">{url}{url}</node>"#).unwrap();
    }
    let node = r##"<node><instance_node url="#n63"/></node>"##;
    let e = from_str(&triangle("1", &library_nodes(&nodes), node)).unwrap_err();
    assert!(e.to_string().contains("too many"), "{e}");
}
