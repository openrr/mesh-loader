use std::{mem, path::PathBuf};

use super::*;
use crate::ShadingModel;

/// The maximum number of triangles created by using geometries more than once.
///
/// Without this limit, a small malicious file could exhaust memory.
const MAX_COPIED_TRIANGLES: usize = 1 << 24;

/// The maximum number of elements visited by following `<instance_node>` elements.
///
/// Without this limit, instances that refer to each other could take infinite
/// or exponential time.
const MAX_INSTANCED_ELEMENTS: usize = 1 << 18;

/// A use of a geometry in a scene.
#[derive(Default)]
struct Instance<'a, 'b> {
    transform: Matrix4x4,
    materials: Option<&'b BTreeMap<&'a str, SemanticMappingTable<'a>>>,
}

pub(super) fn build(doc: &Document<'_>, dir: Option<&Path>) -> io::Result<common::Scene> {
    let mut meshes = Vec::with_capacity(doc.library_geometries.geometries.len());
    let mut materials = Vec::with_capacity(doc.library_geometries.geometries.len());
    let mut instance_geometry_map = HashMap::new();
    let mut instance_material_map = HashMap::new();

    let library = &doc.library_visual_scenes;
    let is_active = |scene: usize| match &doc.scene.instance_visual_scene {
        Some(active) => library.nodes[scene].id == Some(active.url.as_str()),
        None => false,
    };
    let mut scenes = library.scenes.clone();
    scenes.sort_by_key(|&scene| !is_active(scene));
    // Reversed to prefer the first one if ids are duplicated.
    let node_ids: HashMap<_, _> = (library.nodes.iter().enumerate().rev())
        .filter_map(|(index, node)| Some((node.id?, index)))
        .collect();
    // Each element is visited at most once unless `<instance_node>` is used.
    let mut remaining =
        library.nodes.iter().map(num_elements).sum::<usize>() + MAX_INSTANCED_ELEMENTS;
    for scene in scenes {
        let transform = if is_active(scene) {
            Matrix4x4::uniform_scale(doc.asset.unit)
        } else {
            Matrix4x4::default()
        };
        for (url, instances) in
            find_instances(&library.nodes, &node_ids, scene, transform, &mut remaining)?
        {
            // Scenes are alternatives to each other, so do not mix their instances.
            instance_geometry_map.entry(url).or_insert(instances);
        }
    }

    // Only used for geometries that the scene does not use.
    for node in &library.nodes {
        for instance_geometry in &node.instance_geometry {
            for (symbol, instance_material) in &instance_geometry.materials {
                if let Some(effect) = get_effect(doc, instance_material) {
                    instance_material_map.insert(*symbol, effect);
                }
            }
        }
    }

    let mut copied_triangles = 0_usize;
    for geometry in doc.library_geometries.geometries.values() {
        let mut mesh = build_mesh(doc, geometry);
        let instances = instance_geometry_map
            .remove(geometry.id)
            .unwrap_or_else(|| vec![Instance::default()]);
        let copies = instances.len() - 1;
        copied_triangles = copied_triangles.saturating_add(mesh.faces.len().saturating_mul(copies));
        if copied_triangles > MAX_COPIED_TRIANGLES {
            bail!("too many instances of geometry {:?}", geometry.id);
        }
        for (i, instance) in instances.iter().enumerate() {
            let mut mesh = if i == copies {
                mem::take(&mut mesh)
            } else {
                mesh.clone()
            };
            if instance.transform != Matrix4x4::default() {
                transform_mesh(&mut mesh, &instance.transform);
            }
            meshes.push(mesh);
            let material = geometry
                .mesh
                .primitives
                .iter()
                .filter_map(|m| m.material)
                // TODO: multiple materials from geometry.mesh.primitives?
                .find_map(|symbol| match instance.materials {
                    Some(materials) => get_effect(doc, materials.get(symbol)?),
                    None => instance_material_map.get(symbol).copied(),
                });
            materials.push(match material {
                Some((name, effect)) => build_material(doc, name, effect, dir),
                None => common::Material::default(),
            });
        }
    }

    Ok(common::Scene { materials, meshes })
}

/// Returns the number of elements [`find_instances`] visits from the node.
fn num_elements(node: &Node<'_>) -> usize {
    node.children.len() + node.instance_node.len() + node.instance_geometry.len()
}

/// Finds all uses of geometries in the given scene, in document order.
fn find_instances<'a, 'b>(
    nodes: &'b [Node<'a>],
    node_ids: &HashMap<&'a str, usize>,
    scene: usize,
    transform: Matrix4x4,
    remaining: &mut usize,
) -> io::Result<HashMap<&'a str, Vec<Instance<'a, 'b>>>> {
    let mut instances: HashMap<_, Vec<_>> = HashMap::new();
    let mut stack = vec![(scene, transform)];
    while let Some((index, mut transform)) = stack.pop() {
        let node = &nodes[index];
        *remaining = match remaining.checked_sub(num_elements(node)) {
            Some(remaining) => remaining,
            None => bail!("too many or recursive <instance_node> elements"),
        };
        transform *= node.transform;
        for instance_geometry in &node.instance_geometry {
            instances
                .entry(instance_geometry.url.as_str())
                .or_default()
                .push(Instance {
                    transform,
                    materials: Some(&instance_geometry.materials),
                });
        }
        // Reversed since the last one is visited first.
        stack.extend(node.children.iter().rev().map(|&child| (child, transform)));
        stack.extend(
            (node.instance_node.iter().rev())
                .filter_map(|url| node_ids.get(url.as_str()))
                .map(|&target| (target, transform)),
        );
    }
    Ok(instances)
}

/// Returns the name of the material and the effect.
fn get_effect<'a, 'b>(
    doc: &'b Document<'a>,
    instance_material: &SemanticMappingTable<'a>,
) -> Option<(Option<&'a str>, &'b Effect<'a>)> {
    // TODO: warn if the material or the effect is not found
    let material = doc.get(&instance_material.target)?;
    let effect = doc.get(&material.instance_effect.url)?;
    Some((material.name, effect))
}

fn build_mesh(doc: &Document<'_>, geometry: &Geometry<'_>) -> common::Mesh {
    let mut mesh = common::Mesh {
        name: geometry.id.to_owned(),
        ..Default::default()
    };

    for prim in (iter::Mesh { doc, xml: geometry }).primitives() {
        #[allow(clippy::cast_possible_truncation)]
        let prev_positions_len = mesh.vertices.len() as u32;
        let p: Vec<_> = prim.positions().collect();
        let n: Vec<_> = prim.normals().collect();
        let t: Vec<_> = prim.texcoords(0).collect();
        let c: Vec<_> = prim.colors().collect();
        let positions_indices = prim.vertex_indices();
        let mut normal_indices = prim.normal_indices();
        let mut texcoord_indices = prim.texcoord_indices(0);
        let mut color_indices = prim.color_indices();
        let mut idx = 0;

        for vertex_idx in positions_indices {
            for vertex_idx in vertex_idx {
                mesh.vertices.push([
                    p[vertex_idx as usize][0],
                    p[vertex_idx as usize][1],
                    p[vertex_idx as usize][2],
                ]);
            }
            if !n.is_empty() {
                if let Some(normal_idx) = normal_indices.next() {
                    for normal_idx in normal_idx {
                        mesh.normals.push([
                            n[normal_idx as usize][0],
                            n[normal_idx as usize][1],
                            n[normal_idx as usize][2],
                        ]);
                    }
                } else {
                    panic!()
                }
            }
            if !t.is_empty() {
                if let Some(texcoord_idx) = texcoord_indices.next() {
                    for texcoord_idx in texcoord_idx {
                        mesh.texcoords[0]
                            .push([t[texcoord_idx as usize][0], t[texcoord_idx as usize][1]]);
                    }
                } else {
                    panic!()
                }
            }
            if !c.is_empty() {
                if let Some(rgb_idx) = color_indices.next() {
                    for rgb_idx in rgb_idx {
                        mesh.colors[0].push([
                            c[rgb_idx as usize][0],
                            c[rgb_idx as usize][1],
                            c[rgb_idx as usize][2],
                            1.,
                        ]);
                    }
                } else {
                    panic!()
                }
            }
            mesh.faces.push([
                prev_positions_len + idx,
                prev_positions_len + (idx + 1),
                prev_positions_len + (idx + 2),
            ]);
            idx += 3;
        }
    }

    mesh
}

fn transform_mesh(mesh: &mut common::Mesh, transform: &Matrix4x4) {
    // Swaps the vertices instead of the indices to keep the indices sequential,
    // which `Mesh::merge` relies on.
    fn flip_winding<T>(v: &mut [T]) {
        for triangle in v.chunks_exact_mut(3) {
            triangle.swap(1, 2);
        }
    }

    for v in &mut mesh.vertices {
        *v *= *transform;
    }
    let normal_matrix = transform.normal_matrix();
    for n in &mut mesh.normals {
        *n = normal_matrix.transform(*n);
    }
    if normal_matrix.is_mirrored {
        flip_winding(&mut mesh.vertices);
        flip_winding(&mut mesh.normals);
        mesh.texcoords.iter_mut().for_each(|v| flip_winding(v));
        mesh.colors.iter_mut().for_each(|v| flip_winding(v));
    }
}

fn build_material(
    doc: &Document<'_>,
    name: Option<&str>,
    effect: &Effect<'_>,
    dir: Option<&Path>,
) -> common::Material {
    fn texture(
        doc: &Document<'_>,
        effect: &Effect<'_>,
        texture: &Texture<'_>,
        dir: Option<&Path>,
    ) -> Option<PathBuf> {
        if texture.texture.is_empty() {
            return None;
        }
        let mut image = None;
        if let Some(sampler) = effect.profile.samplers.get(texture.texture) {
            if let Some(surface) = effect.profile.surfaces.get(sampler.source) {
                if let Some(i) = doc.get(&surface.init_from) {
                    image = Some(i);
                }
            }
        }
        if image.is_none() {
            if let Some(i) = doc.library_images.images.get(&texture.texture) {
                image = Some(i);
            }
        }
        if let Some(image) = image {
            match &image.source {
                ImageSource::Data(_data) => {} // TODO
                ImageSource::InitFrom(mut p) => {
                    // There is an exporter writes empty <init_from/> tag
                    if p.is_empty() {
                        return None;
                    }
                    match dir {
                        Some(dir) => {
                            // TODO
                            p = p.strip_prefix("file://").unwrap_or(p);
                            let tmp: String;
                            if p.contains('\\') {
                                tmp = p.replace('\\', "/");
                                p = &*tmp;
                            }
                            if p.starts_with("/..") {
                                p = p.strip_prefix('/').unwrap_or(p);
                            }
                            let p = dir.join(p);
                            if p.exists() {
                                return Some(p);
                            }
                        }
                        None => return Some(p.into()),
                    }
                }
                ImageSource::Skip => {}
            }
        }
        None
    }

    let mut mat = common::Material::default();

    if let Some(name) = name {
        mat.name = name.to_owned();
    }

    mat.shading_model = match effect.profile.technique.ty {
        _ if effect.profile.technique.faceted => Some(ShadingModel::Flat),
        ShadeType::Constant => Some(ShadingModel::NoShading),
        ShadeType::Lambert => Some(ShadingModel::Gouraud),
        ShadeType::Blinn => Some(ShadingModel::Blinn),
        ShadeType::Phong => Some(ShadingModel::Phong),
    };

    // mat.two_sided = Some(effect.profile.technique.double_sided);
    // mat.wireframe = Some(effect.profile.technique.wireframe);

    mat.color.ambient = Some(effect.profile.technique.ambient.color);
    mat.color.diffuse = Some(effect.profile.technique.diffuse.color);
    mat.color.specular = Some(effect.profile.technique.specular.color);
    mat.color.emissive = Some(effect.profile.technique.emission.color);
    mat.color.reflective = Some(effect.profile.technique.reflective.color);

    mat.shininess = Some(effect.profile.technique.shininess);
    mat.reflectivity = Some(effect.profile.technique.reflectivity);
    mat.index_of_refraction = Some(effect.profile.technique.index_of_refraction);

    // Refs: https://github.com/assimp/assimp/blob/v5.3.1/code/AssetLib/Collada/ColladaLoader.cpp#L1588
    let mut transparency = effect.profile.technique.transparency;
    let mut transparent = effect.profile.technique.transparent.color;
    if transparency >= 0. && transparency <= 1. {
        if effect.profile.technique.rgb_transparency {
            transparency *=
                0.212671 * transparent[0] + 0.715160 * transparent[1] + 0.072169 * transparent[2];
            transparent[3] = 1.;
            mat.color.transparent = Some(transparent);
        } else {
            transparency *= transparent[3];
        }
        if effect.profile.technique.invert_transparency {
            transparency = 1. - transparency;
        }
        if effect.profile.technique.has_transparency || transparency < 1. {
            mat.opacity = Some(transparency);
        }
    }

    if let Some(p) = texture(doc, effect, &effect.profile.technique.ambient.texture, dir) {
        // Refs: https://github.com/assimp/assimp/blob/v5.3.1/code/AssetLib/Collada/ColladaLoader.cpp#L1619
        mat.texture.lightmap = Some(p);
    }
    if let Some(p) = texture(doc, effect, &effect.profile.technique.emission.texture, dir) {
        mat.texture.emissive = Some(p);
    }
    if let Some(p) = texture(doc, effect, &effect.profile.technique.specular.texture, dir) {
        mat.texture.specular = Some(p);
    }
    if let Some(p) = texture(doc, effect, &effect.profile.technique.diffuse.texture, dir) {
        mat.texture.diffuse = Some(p);
    }
    if let Some(p) = texture(doc, effect, &effect.profile.technique.bump, dir) {
        mat.texture.normal = Some(p);
    }
    if let Some(p) = texture(
        doc,
        effect,
        &effect.profile.technique.transparent.texture,
        dir,
    ) {
        mat.texture.opacity = Some(p);
    }
    if let Some(p) = texture(
        doc,
        effect,
        &effect.profile.technique.reflective.texture,
        dir,
    ) {
        mat.texture.reflection = Some(p);
    }

    mat
}
