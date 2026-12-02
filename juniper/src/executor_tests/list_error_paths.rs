//! Tests for list indices in `ExecutionError::path()` (issue #491).

use std::pin::Pin;

use futures::{StreamExt as _, stream};
use serde_json::json;

use crate::{
    DefaultScalarValue, EmptyMutation, EmptySubscription, Executor, FieldError, FieldResult,
    GraphQLUnion, PathSegment, RootNode, Value, executor::ExecutionError, graphql,
    graphql_interface, graphql_object, graphql_subscription, http::GraphQLResponse,
    parser::SourcePosition,
};

struct Human {
    id: &'static str,
    name: &'static str,
    friends: Vec<Human>,
}

#[graphql_object(impl = CharacterValue, scalar = DefaultScalarValue)]
impl Human {
    fn id(&self) -> &str {
        self.id
    }

    fn name(&self) -> FieldResult<Option<&str>> {
        if self.name == "testing" {
            Ok(Some(self.name))
        } else {
            Err(FieldError::new(
                "DENIED",
                graphql::value!({ "internal_error": "DENIED" }),
            ))
        }
    }

    fn required_name(&self) -> FieldResult<&str> {
        if self.name == "testing" {
            Ok(self.name)
        } else {
            Err(FieldError::from("DENIED"))
        }
    }

    fn friends(&self) -> &[Human] {
        &self.friends
    }

    fn look_ahead_field_name(&self, executor: &Executor<()>) -> String {
        executor.look_ahead().field_name().to_owned()
    }
}

#[expect(dead_code, reason = "GraphQL schema testing")]
#[graphql_interface(for = Human, scalar = DefaultScalarValue)]
trait Character {
    fn id(&self) -> &str;
}

#[derive(GraphQLUnion)]
#[graphql(scalar = DefaultScalarValue)]
enum SearchResult {
    Human(Human),
}

struct Query {
    slice_items: Vec<Human>,
}

impl Query {
    fn sample() -> Self {
        Self {
            slice_items: vec![
                Human {
                    id: "0",
                    name: "testing",
                    friends: vec![],
                },
                Human {
                    id: "1",
                    name: "denied",
                    friends: vec![],
                },
            ],
        }
    }
}

#[graphql_object(scalar = DefaultScalarValue)]
impl Query {
    fn humans() -> Vec<Human> {
        vec![
            Human {
                id: "testing",
                name: "testing",
                friends: vec![Human {
                    id: "456",
                    name: "not_testing",
                    friends: vec![],
                }],
            },
            Human {
                id: "Luke",
                name: "Luke",
                friends: vec![Human {
                    id: "456",
                    name: "not_testing",
                    friends: vec![],
                }],
            },
        ]
    }

    fn slice_humans(&self) -> &[Human] {
        &self.slice_items
    }

    fn array_humans() -> [Human; 3] {
        [
            Human {
                id: "0",
                name: "testing",
                friends: vec![],
            },
            Human {
                id: "1",
                name: "testing",
                friends: vec![],
            },
            Human {
                id: "2",
                name: "denied",
                friends: vec![],
            },
        ]
    }

    fn matrix_non_null() -> Vec<Vec<Human>> {
        vec![
            vec![Human {
                id: "0-0",
                name: "testing",
                friends: vec![],
            }],
            vec![
                Human {
                    id: "1-0",
                    name: "testing",
                    friends: vec![],
                },
                Human {
                    id: "1-1",
                    name: "denied",
                    friends: vec![],
                },
            ],
        ]
    }

    fn matrix_nullable_outer() -> Vec<Option<Vec<Human>>> {
        vec![
            Some(vec![
                Human {
                    id: "0-0",
                    name: "testing",
                    friends: vec![],
                },
                Human {
                    id: "0-1",
                    name: "denied",
                    friends: vec![],
                },
            ]),
            Some(vec![Human {
                id: "1-0",
                name: "testing",
                friends: vec![],
            }]),
        ]
    }

    fn matrix_nullable_inner() -> Vec<Vec<Option<Human>>> {
        vec![
            vec![Some(Human {
                id: "0-0",
                name: "testing",
                friends: vec![],
            })],
            vec![
                Some(Human {
                    id: "1-0",
                    name: "denied",
                    friends: vec![],
                }),
                Some(Human {
                    id: "1-1",
                    name: "testing",
                    friends: vec![],
                }),
            ],
        ]
    }

    fn characters() -> Vec<CharacterValue> {
        vec![
            Human {
                id: "0",
                name: "testing",
                friends: vec![],
            }
            .into(),
            Human {
                id: "1",
                name: "denied",
                friends: vec![],
            }
            .into(),
        ]
    }

    fn search() -> Vec<SearchResult> {
        vec![
            SearchResult::Human(Human {
                id: "0",
                name: "testing",
                friends: vec![],
            }),
            SearchResult::Human(Human {
                id: "1",
                name: "denied",
                friends: vec![],
            }),
        ]
    }
}

async fn execute_both(
    document: &str,
) -> [(Value, Vec<ExecutionError<crate::DefaultScalarValue>>); 2] {
    let query = Query::sample();
    let schema = RootNode::new(query, EmptyMutation::new(), EmptySubscription::new());
    [
        crate::execute(document, None, &schema, &graphql::vars! {}, &())
            .await
            .expect("async execution failed"),
        crate::execute_sync(document, None, &schema, &graphql::vars! {}, &())
            .expect("sync execution failed"),
    ]
}

#[tokio::test]
async fn issue_491_nested_lists_serialize_integer_indices_in_json() {
    let doc = r"{
        humans {
            id
            name
            friends {
                id
                name
            }
        }
    }";

    for result in execute_both(doc).await {
        let response = GraphQLResponse::from_result(Ok(result));
        let serialized = serde_json::to_value(&response).unwrap();

        assert_eq!(
            serialized,
            json!({
                "data": {
                    "humans": [
                        {
                            "id": "testing",
                            "name": "testing",
                            "friends": [
                                {
                                    "id": "456",
                                    "name": null,
                                }
                            ],
                        },
                        {
                            "id": "Luke",
                            "name": null,
                            "friends": [
                                {
                                    "id": "456",
                                    "name": null,
                                }
                            ],
                        },
                    ],
                },
                "errors": [
                    {
                        "message": "DENIED",
                        "locations": [{"line": 4, "column": 13}],
                        "path": ["humans", 1, "name"],
                        "extensions": {"internal_error": "DENIED"},
                    },
                    {
                        "message": "DENIED",
                        "locations": [{"line": 7, "column": 17}],
                        "path": ["humans", 0, "friends", 0, "name"],
                        "extensions": {"internal_error": "DENIED"},
                    },
                    {
                        "message": "DENIED",
                        "locations": [{"line": 7, "column": 17}],
                        "path": ["humans", 1, "friends", 0, "name"],
                        "extensions": {"internal_error": "DENIED"},
                    },
                ],
            }),
        );
    }
}

#[tokio::test]
async fn slice_and_fixed_array_include_indices_and_aliases() {
    let doc = r"{
        mySlice: sliceHumans {
            id
            aliasName: name
            lookAheadFieldName
        }
        myArray: arrayHumans {
            id
            name
        }
    }";

    for (value, errors) in execute_both(doc).await {
        assert_eq!(
            value,
            graphql::value!({
                "mySlice": [
                    {"id": "0", "aliasName": "testing", "lookAheadFieldName": "lookAheadFieldName"},
                    {"id": "1", "aliasName": null, "lookAheadFieldName": "lookAheadFieldName"},
                ],
                "myArray": [
                    {"id": "0", "name": "testing"},
                    {"id": "1", "name": "testing"},
                    {"id": "2", "name": null},
                ],
            }),
        );

        let paths: Vec<&[PathSegment]> = errors.iter().map(ExecutionError::path).collect();
        assert_eq!(
            paths,
            [
                &[PathSegment::from("mySlice"), 1.into(), "aliasName".into(),][..],
                &[PathSegment::from("myArray"), 2.into(), "name".into()][..],
            ],
        );
    }
}

#[tokio::test]
async fn multidimensional_lists_respect_nullability_and_record_indices() {
    for (value, errors) in execute_both("{ matrixNonNull { requiredName } }").await {
        assert_eq!(value, graphql::value!(null));
        assert_eq!(
            errors,
            [ExecutionError::new(
                SourcePosition::new(18, 0, 18),
                [
                    PathSegment::from("matrixNonNull"),
                    1.into(),
                    1.into(),
                    "requiredName".into(),
                ],
                FieldError::from("DENIED"),
            )],
        );
    }

    for (value, errors) in execute_both("{ matrixNullableOuter { requiredName } }").await {
        assert_eq!(
            value,
            graphql::value!({
                "matrixNullableOuter": [
                    null,
                    [{"requiredName": "testing"}],
                ],
            }),
        );
        assert_eq!(
            errors,
            [ExecutionError::new(
                SourcePosition::new(24, 0, 24),
                [
                    PathSegment::from("matrixNullableOuter"),
                    0.into(),
                    1.into(),
                    "requiredName".into(),
                ],
                FieldError::from("DENIED"),
            )],
        );
    }

    for (value, errors) in execute_both("{ matrixNullableInner { requiredName } }").await {
        assert_eq!(
            value,
            graphql::value!({
                "matrixNullableInner": [
                    [{"requiredName": "testing"}],
                    [null, {"requiredName": "testing"}],
                ],
            }),
        );
        assert_eq!(
            errors,
            [ExecutionError::new(
                SourcePosition::new(24, 0, 24),
                [
                    PathSegment::from("matrixNullableInner"),
                    1.into(),
                    0.into(),
                    "requiredName".into(),
                ],
                FieldError::from("DENIED"),
            )],
        );
    }
}

#[tokio::test]
async fn fragments_on_interfaces_and_unions_in_lists_include_indices() {
    let doc = r"
        query {
            characters {
                id
                ...HumanFields
            }
            search {
                ... on Human {
                    name
                }
            }
        }
        fragment HumanFields on Human {
            name
        }
    ";

    for (value, errors) in execute_both(doc).await {
        assert_eq!(
            value,
            graphql::value!({
                "characters": [
                    {"id": "0", "name": "testing"},
                    {"id": "1", "name": null},
                ],
                "search": [
                    {"name": "testing"},
                    {"name": null},
                ],
            }),
        );

        let paths: Vec<&[PathSegment]> = errors.iter().map(ExecutionError::path).collect();
        assert_eq!(
            paths,
            [
                &[PathSegment::from("search"), 1.into(), "name".into()][..],
                &[PathSegment::from("characters"), 1.into(), "name".into()][..],
            ],
        );
    }
}

struct Subscription;

type HumansStream = Pin<Box<dyn futures::Stream<Item = Vec<Human>> + Send>>;

#[graphql_subscription(scalar = DefaultScalarValue)]
impl Subscription {
    async fn humans_stream() -> HumansStream {
        Box::pin(stream::once(async {
            vec![
                Human {
                    id: "0",
                    name: "testing",
                    friends: vec![],
                },
                Human {
                    id: "1",
                    name: "denied",
                    friends: vec![],
                },
            ]
        }))
    }
}

#[tokio::test]
async fn subscription_stream_list_errors_include_indices() {
    let schema = RootNode::new(Query::sample(), EmptyMutation::new(), Subscription);
    let (stream_val, errs) = crate::resolve_into_stream(
        "subscription { humansStream { id name } }",
        None,
        &schema,
        &graphql::vars! {},
        &(),
    )
    .await
    .unwrap();
    assert_eq!(errs, []);

    let Value::Object(fields) = stream_val else {
        panic!("expected subscription object");
    };
    let (_, Value::Scalar(mut stream)) = fields.into_iter().next().unwrap() else {
        panic!("expected stream scalar");
    };

    let item = stream.next().await.unwrap();
    let item_errs = item.unwrap_err();
    assert_eq!(item_errs.len(), 1);
    assert_eq!(
        item_errs[0].path(),
        [PathSegment::from("humansStream"), 1.into(), "name".into()],
    );
}

mod direct_item_error {
    use arcstr::ArcStr;

    use crate::{
        BoxFuture, DefaultScalarValue, EmptyMutation, EmptySubscription, ExecutionResult, Executor,
        FieldError, GraphQLType, GraphQLValue, GraphQLValueAsync, PathSegment, Registry, RootNode,
        Selection, executor::ExecutionError, graphql, graphql_object, macros::reflect,
        marker::IsOutputType, parser::SourcePosition, schema::meta::MetaType,
    };

    struct DirectItem(i32);

    impl GraphQLType<DefaultScalarValue> for DirectItem {
        fn name(_: &Self::TypeInfo) -> Option<ArcStr> {
            Some("DirectItem".into())
        }

        fn meta(
            info: &Self::TypeInfo,
            registry: &mut Registry<DefaultScalarValue>,
        ) -> MetaType<DefaultScalarValue> {
            let fields = &[
                registry.field::<i32>("id", &()),
                registry.field::<String>("parentField", &()),
            ];
            registry.build_object_type::<Self>(info, fields).into_meta()
        }
    }

    impl GraphQLValue<DefaultScalarValue> for DirectItem {
        type Context = ();
        type TypeInfo = ();

        fn type_name(&self, info: &Self::TypeInfo) -> Option<ArcStr> {
            <Self as GraphQLType>::name(info)
        }

        fn resolve(
            &self,
            _: &Self::TypeInfo,
            _: Option<&[Selection<DefaultScalarValue>]>,
            executor: &Executor<Self::Context>,
        ) -> ExecutionResult {
            let field_name = executor.look_ahead().field_original_name();
            if self.0 == 1 {
                Err(FieldError::from("direct item failure"))
            } else {
                Ok(graphql::value!({"id": (self.0), "parentField": field_name}))
            }
        }
    }

    impl GraphQLValueAsync<DefaultScalarValue> for DirectItem {
        fn resolve_async<'a>(
            &'a self,
            _: &'a Self::TypeInfo,
            _: Option<&'a [Selection<DefaultScalarValue>]>,
            executor: &'a Executor<Self::Context>,
        ) -> BoxFuture<'a, ExecutionResult> {
            Box::pin(async move {
                let field_name = executor.look_ahead().field_original_name();
                if self.0 == 1 {
                    tokio::task::yield_now().await;
                    Err(FieldError::from("direct item failure"))
                } else {
                    Ok(graphql::value!({"id": (self.0), "parentField": field_name}))
                }
            })
        }
    }

    impl IsOutputType<DefaultScalarValue> for DirectItem {}

    impl reflect::BaseType<DefaultScalarValue> for DirectItem {
        const NAME: reflect::Type = "DirectItem";
    }

    impl reflect::BaseSubTypes<DefaultScalarValue> for DirectItem {
        const NAMES: reflect::Types = &[<Self as reflect::BaseType<DefaultScalarValue>>::NAME];
    }

    impl reflect::WrappedType<DefaultScalarValue> for DirectItem {
        const VALUE: reflect::WrappedValue = 1;
    }

    struct DirectQuery;

    #[graphql_object(scalar = DefaultScalarValue)]
    impl DirectQuery {
        fn nullable_items() -> Vec<Option<DirectItem>> {
            vec![
                Some(DirectItem(0)),
                Some(DirectItem(1)),
                Some(DirectItem(2)),
            ]
        }

        fn non_null_items() -> Vec<DirectItem> {
            vec![DirectItem(0), DirectItem(1), DirectItem(2)]
        }
    }

    #[tokio::test]
    async fn item_level_resolution_error_records_item_index() {
        let schema = RootNode::new(DirectQuery, EmptyMutation::new(), EmptySubscription::new());

        for (value, errors) in [
            crate::execute(
                "{ items: nullableItems { id parentField } }",
                None,
                &schema,
                &graphql::vars! {},
                &(),
            )
            .await
            .unwrap(),
            crate::execute_sync(
                "{ items: nullableItems { id parentField } }",
                None,
                &schema,
                &graphql::vars! {},
                &(),
            )
            .unwrap(),
        ] {
            assert_eq!(
                value,
                graphql::value!({
                    "items": [
                        {"id": 0, "parentField": "nullableItems"},
                        null,
                        {"id": 2, "parentField": "nullableItems"},
                    ],
                }),
            );
            assert_eq!(
                errors,
                [ExecutionError::new(
                    SourcePosition::new(2, 0, 2),
                    [PathSegment::from("items"), 1.into()],
                    FieldError::from("direct item failure"),
                )],
            );
        }

        for (value, errors) in [
            crate::execute(
                "{ nonNullItems { id } }",
                None,
                &schema,
                &graphql::vars! {},
                &(),
            )
            .await
            .unwrap(),
            crate::execute_sync(
                "{ nonNullItems { id } }",
                None,
                &schema,
                &graphql::vars! {},
                &(),
            )
            .unwrap(),
        ] {
            assert_eq!(value, graphql::value!(null));
            assert_eq!(
                errors,
                [ExecutionError::new(
                    SourcePosition::new(2, 0, 2),
                    [PathSegment::from("nonNullItems"), 1.into()],
                    FieldError::from("direct item failure"),
                )],
            );
        }
    }
}
