//! Shared fixtures for the fuzz targets: a small static schema (query/mutation/subscription)
//! and a small dynamic schema, both with explicit depth and complexity limits.
use async_graphql::{
    dynamic, futures_util::stream, ComplexObject, Enum, EmptyMutation, EmptySubscription, ID,
    InputObject, Object, Schema, SimpleObject, Subscription,
};
use std::sync::OnceLock;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(InputObject)]
pub struct Point {
    pub x: i32,
    pub y: i32,
    pub label: Option<String>,
    pub colors: Option<Vec<Color>>,
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Item {
    pub id: ID,
    pub name: String,
    pub tags: Vec<String>,
    pub color: Color,
}

#[ComplexObject]
impl Item {
    async fn doubled(&self, by: Option<f64>) -> f64 {
        by.unwrap_or(2.0) * 2.0
    }
}

pub struct Query;

#[Object]
impl Query {
    async fn add(&self, a: i32, b: i32) -> i32 {
        a.wrapping_add(b)
    }
    async fn echo(&self, s: String) -> String {
        s
    }
    async fn float(&self, f: f64) -> f64 {
        f
    }
    async fn color(&self, c: Color) -> Color {
        c
    }
    async fn items(&self, n: Option<i32>, p: Option<Point>) -> Vec<Item> {
        let n = n.unwrap_or(2).clamp(0, 5);
        let label = p.and_then(|p| p.label).unwrap_or_default();
        (0..n)
            .map(|i| Item {
                id: ID::from(i.to_string()),
                name: format!("item{i}{label}"),
                tags: vec!["a".into(), "b".into()],
                color: Color::Green,
            })
            .collect()
    }
}

pub struct Mutation;

#[Object]
impl Mutation {
    async fn point(&self, p: Point) -> i32 {
        p.x.wrapping_add(p.y)
    }
}

pub struct Subs;

#[Subscription]
impl Subs {
    async fn counter(&self, n: Option<i32>) -> impl stream::Stream<Item = i32> {
        stream::iter(0..n.unwrap_or(2).clamp(0, 4))
    }
}

pub type StaticSchema = Schema<Query, Mutation, Subs>;
pub type QueryOnly = Schema<Query, EmptyMutation, EmptySubscription>;

pub fn static_schema() -> &'static StaticSchema {
    static S: OnceLock<StaticSchema> = OnceLock::new();
    S.get_or_init(|| {
        Schema::build(Query, Mutation, Subs)
            .limit_depth(16)
            .limit_complexity(200)
            .finish()
    })
}

pub fn dynamic_schema() -> &'static dynamic::Schema {
    use async_graphql::Value;
    use dynamic::*;
    static S: OnceLock<dynamic::Schema> = OnceLock::new();
    S.get_or_init(|| {
        let color = Enum::new("Color").item("RED").item("GREEN").item("BLUE");
        let point = InputObject::new("Point")
            .field(InputValue::new("x", TypeRef::named_nn(TypeRef::INT)))
            .field(InputValue::new("y", TypeRef::named(TypeRef::INT)))
            .field(InputValue::new("label", TypeRef::named(TypeRef::STRING)))
            .field(InputValue::new("colors", TypeRef::named_list("Color")));
        let item = Object::new("Item")
            .field(Field::new("id", TypeRef::named_nn(TypeRef::ID), |ctx| {
                FieldFuture::new(async move {
                    let v = ctx.parent_value.try_downcast_ref::<i32>()?;
                    Ok(Some(Value::from(v.to_string())))
                })
            }))
            .field(Field::new("score", TypeRef::named_nn(TypeRef::FLOAT), |ctx| {
                FieldFuture::new(async move {
                    let v = ctx.parent_value.try_downcast_ref::<i32>()?;
                    Ok(Some(Value::from(*v as f64 * 1.5)))
                })
            }))
            .field(Field::new("color", TypeRef::named_nn("Color"), |_| {
                FieldFuture::new(async move { Ok(Some(Value::Enum(async_graphql::Name::new("GREEN")))) })
            }));
        let query = Object::new("Query")
            .field(
                Field::new("items", TypeRef::named_nn_list_nn("Item"), |ctx| {
                    FieldFuture::new(async move {
                        let n = match ctx.args.get("n") {
                            Some(v) => v.i64()?,
                            None => 2,
                        }
                        .clamp(0, 5) as i32;
                        Ok(Some(FieldValue::list((0..n).map(FieldValue::owned_any))))
                    })
                })
                .argument(InputValue::new("n", TypeRef::named(TypeRef::INT)))
                .argument(InputValue::new("p", TypeRef::named("Point"))),
            )
            .field(
                Field::new("echo", TypeRef::named_nn(TypeRef::STRING), |ctx| {
                    FieldFuture::new(async move {
                        let s = ctx.args.try_get("s")?.string()?.to_string();
                        Ok(Some(Value::from(s)))
                    })
                })
                .argument(InputValue::new("s", TypeRef::named_nn(TypeRef::STRING))),
            )
            .field(
                Field::new("color", TypeRef::named("Color"), |ctx| {
                    FieldFuture::new(async move {
                        let c = ctx.args.try_get("c")?.enum_name()?.to_string();
                        Ok(Some(Value::Enum(async_graphql::Name::new(c))))
                    })
                })
                .argument(InputValue::new("c", TypeRef::named_nn("Color"))),
            );
        Schema::build(query.type_name(), None, None)
            .limit_depth(16)
            .limit_complexity(200)
            .register(color)
            .register(point)
            .register(item)
            .register(query)
            .finish()
            .expect("dynamic schema")
    })
}
