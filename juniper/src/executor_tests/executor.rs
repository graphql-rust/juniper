mod field_execution {
    use crate::{
        graphql, graphql_object,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct DataType;
    struct DeepDataType;

    #[graphql_object]
    impl DataType {
        fn a() -> &'static str {
            "Apple"
        }
        fn b() -> &'static str {
            "Banana"
        }
        fn c() -> &'static str {
            "Cookie"
        }
        fn d() -> &'static str {
            "Donut"
        }
        fn e() -> &'static str {
            "Egg"
        }
        fn f() -> &'static str {
            "Fish"
        }

        fn pic(size: Option<i32>) -> String {
            format!("Pic of size: {}", size.unwrap_or(50))
        }

        fn deep() -> DeepDataType {
            DeepDataType
        }
    }

    #[graphql_object]
    impl DeepDataType {
        fn a() -> &'static str {
            "Already Been Done"
        }
        fn b() -> &'static str {
            "Boring"
        }
        fn c() -> Vec<Option<&'static str>> {
            vec![Some("Contrived"), None, Some("Confusing")]
        }

        fn deeper() -> Vec<Option<DataType>> {
            vec![Some(DataType), None, Some(DataType)]
        }
    }

    #[tokio::test]
    async fn test() {
        let schema = RootNode::new(
            DataType,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"
            query Example($size: Int) {
                a,
                b,
                x: c
                ...c
                f
                ...on DataType {
                    pic(size: $size)
                }
                deep {
                    a
                    b
                    c
                    deeper {
                        a
                        b
                    }
                }
            }

            fragment c on DataType {
                d
                e
            }
        ";
        let vars = graphql::vars! {"size": 100};

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(
            result,
            graphql::value!({
                "a": "Apple",
                "b": "Banana",
                "x": "Cookie",
                "d": "Donut",
                "e": "Egg",
                "f": "Fish",
                "pic": "Pic of size: 100",
                "deep": {
                    "a": "Already Been Done",
                    "b": "Boring",
                    "c": ["Contrived", null, "Confusing"],
                    "deeper": [
                        {
                            "a": "Apple",
                            "b": "Banana",
                        },
                        null,
                        {
                            "a": "Apple",
                            "b": "Banana",
                        },
                    ],
                },
            }),
        );
    }
}

mod non_null_null_result {
    use std::future;

    use arcstr::ArcStr;

    use crate::{
        BoxFuture, DefaultScalarValue, EmptyMutation, EmptySubscription, ExecutionResult, Executor,
        FieldError, FieldResult, GraphQLType, GraphQLValue, GraphQLValueAsync, Registry, RootNode,
        Value, executor::ExecutionError, graphql, graphql_object, macros::reflect,
        marker::IsOutputType, parser::SourcePosition, schema::meta::MetaType,
        types::base::Arguments,
    };

    struct Query;

    impl GraphQLType<DefaultScalarValue> for Query {
        fn name(_: &Self::TypeInfo) -> Option<ArcStr> {
            Some("Query".into())
        }

        fn meta(
            info: &Self::TypeInfo,
            registry: &mut Registry<DefaultScalarValue>,
        ) -> MetaType<DefaultScalarValue> {
            let fields = &[registry.field::<String>("critical", &())];
            registry.build_object_type::<Self>(info, fields).into_meta()
        }
    }

    impl GraphQLValue<DefaultScalarValue> for Query {
        type Context = ();
        type TypeInfo = ();

        fn type_name(&self, info: &Self::TypeInfo) -> Option<ArcStr> {
            <Self as GraphQLType>::name(info)
        }

        fn resolve_field(
            &self,
            _: &Self::TypeInfo,
            _: &str,
            _: &Arguments<DefaultScalarValue>,
            _: &Executor<Self::Context>,
        ) -> ExecutionResult {
            Ok(Value::null())
        }
    }

    impl GraphQLValueAsync<DefaultScalarValue> for Query {
        fn resolve_field_async<'a>(
            &'a self,
            _: &'a Self::TypeInfo,
            _: &'a str,
            _: Arguments<'a, DefaultScalarValue>,
            _: Executor<'a, 'a, Self::Context>,
        ) -> BoxFuture<'a, ExecutionResult> {
            Box::pin(future::ready(Ok(Value::null())))
        }
    }

    fn schema() -> RootNode<Query, EmptyMutation, EmptySubscription> {
        RootNode::new(Query, EmptyMutation::new(), EmptySubscription::new())
    }

    #[tokio::test]
    async fn direct_null_from_non_null_field_is_reported() {
        let document = "{ critical }";

        for (value, errors) in [
            crate::execute(document, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(document, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            assert_eq!(value, graphql::value!(null));
            assert_eq!(
                errors,
                [ExecutionError::new(
                    SourcePosition::new(2, 0, 2),
                    &["critical"],
                    FieldError::new(
                        "Cannot return null for non-nullable field Query.critical.",
                        graphql::value!(null),
                    ),
                )],
            );
        }
    }

    /// Object with a non-null `value` field that resolves to `null`.
    struct NullValue;

    impl GraphQLType<DefaultScalarValue> for NullValue {
        fn name(_: &Self::TypeInfo) -> Option<ArcStr> {
            Some("NullValue".into())
        }

        fn meta(
            info: &Self::TypeInfo,
            registry: &mut Registry<DefaultScalarValue>,
        ) -> MetaType<DefaultScalarValue> {
            let fields = &[registry.field::<String>("value", &())];
            registry.build_object_type::<Self>(info, fields).into_meta()
        }
    }

    impl GraphQLValue<DefaultScalarValue> for NullValue {
        type Context = ();
        type TypeInfo = ();

        fn type_name(&self, info: &Self::TypeInfo) -> Option<ArcStr> {
            <Self as GraphQLType>::name(info)
        }

        fn resolve_field(
            &self,
            _: &Self::TypeInfo,
            _: &str,
            _: &Arguments<DefaultScalarValue>,
            _: &Executor<Self::Context>,
        ) -> ExecutionResult {
            Ok(Value::null())
        }
    }

    impl GraphQLValueAsync<DefaultScalarValue> for NullValue {
        fn resolve_field_async<'a>(
            &'a self,
            _: &'a Self::TypeInfo,
            _: &'a str,
            _: Arguments<'a, DefaultScalarValue>,
            _: Executor<'a, 'a, Self::Context>,
        ) -> BoxFuture<'a, ExecutionResult> {
            Box::pin(future::ready(Ok(Value::null())))
        }
    }

    // `#[graphql_object]` requires these traits for the types of its fields. Derived types
    // implement the traits automatically.
    impl IsOutputType<DefaultScalarValue> for NullValue {}

    impl reflect::BaseType<DefaultScalarValue> for NullValue {
        const NAME: reflect::Type = "NullValue";
    }

    impl reflect::BaseSubTypes<DefaultScalarValue> for NullValue {
        const NAMES: reflect::Types = &[<Self as reflect::BaseType<DefaultScalarValue>>::NAME];
    }

    impl reflect::WrappedType<DefaultScalarValue> for NullValue {
        const VALUE: reflect::WrappedValue = 1;
    }

    struct Nested;

    #[graphql_object(scalar = DefaultScalarValue)]
    impl Nested {
        fn null_value() -> NullValue {
            NullValue
        }

        fn failing() -> FieldResult<String> {
            Err("failure".into())
        }
    }

    struct NestedQuery;

    #[graphql_object(scalar = DefaultScalarValue)]
    impl NestedQuery {
        fn nested() -> Option<Nested> {
            Some(Nested)
        }

        fn non_null_nested() -> Nested {
            Nested
        }
    }

    /// Executes `document` against a [`NestedQuery`] schema asynchronously and synchronously.
    async fn execute_nested(
        document: &str,
    ) -> [(Value, Vec<ExecutionError<DefaultScalarValue>>); 2] {
        let schema = RootNode::new(NestedQuery, EmptyMutation::new(), EmptySubscription::new());
        [
            crate::execute(document, None, &schema, &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(document, None, &schema, &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ]
    }

    fn null_value_error(index: usize, path: &[&str]) -> ExecutionError<DefaultScalarValue> {
        ExecutionError::new(
            SourcePosition::new(index, 0, index),
            path,
            FieldError::new(
                "Cannot return null for non-nullable field NullValue.value.",
                graphql::value!(null),
            ),
        )
    }

    #[tokio::test]
    async fn null_propagates_to_nearest_nullable_parent() {
        for (value, errors) in execute_nested("{ nested { nullValue { value } } }").await {
            assert_eq!(value, graphql::value!({"nested": null}));
            assert_eq!(
                errors,
                [null_value_error(23, &["nested", "nullValue", "value"])],
            );
        }
    }

    #[tokio::test]
    async fn non_null_parents_add_no_error_for_null_child() {
        for (value, errors) in execute_nested("{ nonNullNested { nullValue { value } } }").await {
            assert_eq!(value, graphql::value!(null));
            assert_eq!(
                errors,
                [null_value_error(
                    30,
                    &["nonNullNested", "nullValue", "value"]
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_null_parent_adds_no_error_for_failed_child() {
        for (value, errors) in execute_nested("{ nonNullNested { failing } }").await {
            assert_eq!(value, graphql::value!(null));
            assert_eq!(
                errors,
                [ExecutionError::new(
                    SourcePosition::new(18, 0, 18),
                    &["nonNullNested", "failing"],
                    FieldError::new("failure", graphql::value!(null)),
                )],
            );
        }
    }
}

mod merge_parallel_fragments {
    use crate::{
        graphql, graphql_object,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct Type;

    #[graphql_object]
    impl Type {
        fn a() -> &'static str {
            "Apple"
        }
        fn b() -> &'static str {
            "Banana"
        }
        fn c() -> &'static str {
            "Cherry"
        }
        fn deep() -> Type {
            Type
        }
    }

    #[tokio::test]
    async fn test() {
        let schema = RootNode::new(
            Type,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"
            { a, ...FragOne, ...FragTwo }
            fragment FragOne on Type {
                b
                deep { b, deeper: deep { b } }
            }
            fragment FragTwo on Type {
                c
                deep { c, deeper: deep { c } }
            }
        ";
        let vars = graphql::vars! {};

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(
            result,
            graphql::value!({
                "a": "Apple",
                "b": "Banana",
                "deep": {
                    "b": "Banana",
                    "deeper": {
                        "b": "Banana",
                        "c": "Cherry",
                    },
                    "c": "Cherry",
                },
                "c": "Cherry",
            }),
        );
    }
}

mod merge_parallel_inline_fragments {
    use crate::{
        graphql, graphql_object,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct Type;
    struct Other;

    #[graphql_object]
    impl Type {
        fn a() -> &'static str {
            "Apple"
        }
        fn b() -> &'static str {
            "Banana"
        }
        fn c() -> &'static str {
            "Cherry"
        }
        fn deep() -> Type {
            Type
        }
        fn other() -> Vec<Other> {
            vec![Other, Other]
        }
    }

    #[graphql_object]
    impl Other {
        fn a() -> &'static str {
            "Apple"
        }
        fn b() -> &'static str {
            "Banana"
        }
        fn c() -> &'static str {
            "Cherry"
        }
        fn deep() -> Type {
            Type
        }
        #[expect(clippy::self_named_constructors, reason = "GraphQL field resolver")]
        fn other() -> Vec<Other> {
            vec![Other, Other]
        }
    }

    #[tokio::test]
    async fn test() {
        let schema = RootNode::new(
            Type,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"
            { a, ...FragOne }
            fragment FragOne on Type {
                b
                deep: deep {
                    b
                    deeper: other {
                        deepest: deep {
                            b
                        }
                    }

                    ... on Type {
                        c
                        deeper: other {
                            deepest: deep {
                                c
                            }
                        }
                    }
                }
                c
            }
        ";
        let vars = graphql::vars! {};

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(
            result,
            graphql::value!({
                "a": "Apple",
                "b": "Banana",
                "deep": {
                    "b": "Banana",
                    "deeper": [{
                        "deepest": {
                            "b": "Banana",
                            "c": "Cherry",
                        },
                    }, {
                        "deepest": {
                            "b": "Banana",
                            "c": "Cherry",
                        },
                    }],
                    "c": "Cherry",
                },
                "c": "Cherry",
            }),
        );
    }
}

mod threads_context_correctly {
    use crate::{
        executor::Context,
        graphql, graphql_object,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct Schema;

    struct TestContext {
        value: String,
    }

    impl Context for TestContext {}

    #[graphql_object(context = TestContext)]
    impl Schema {
        fn a(context: &TestContext) -> String {
            context.value.clone()
        }
    }

    #[tokio::test]
    async fn test() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<TestContext>::new(),
            EmptySubscription::<TestContext>::new(),
        );
        let doc = r"{ a }";
        let vars = graphql::vars! {};

        let (result, errs) = crate::execute(
            doc,
            None,
            &schema,
            &vars,
            &TestContext {
                value: "Context value".into(),
            },
        )
        .await
        .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(result, graphql::value!({"a": "Context value"}));
    }
}

mod dynamic_context_switching {
    use indexmap::IndexMap;

    use crate::{
        Executor, ScalarValue,
        executor::{Context, ExecutionError, FieldError, FieldResult},
        graphql, graphql_object,
        parser::SourcePosition,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct Schema;

    struct InnerContext {
        value: String,
    }

    struct OuterContext {
        items: IndexMap<i32, InnerContext>,
    }

    impl Context for OuterContext {}
    impl Context for InnerContext {}

    struct ItemRef;

    #[graphql_object(context = OuterContext)]
    impl Schema {
        fn item_opt<'e, S: ScalarValue>(
            executor: &'e Executor<'_, '_, OuterContext, S>,
            _context: &OuterContext,
            key: i32,
        ) -> Option<(&'e InnerContext, ItemRef)> {
            executor.context().items.get(&key).map(|c| (c, ItemRef))
        }

        fn item_res(context: &OuterContext, key: i32) -> FieldResult<(&InnerContext, ItemRef)> {
            let res = context
                .items
                .get(&key)
                .ok_or(format!("Could not find key {key}"))
                .map(|c| (c, ItemRef))?;
            Ok(res)
        }

        fn item_res_opt(
            context: &OuterContext,
            key: i32,
        ) -> FieldResult<Option<(&InnerContext, ItemRef)>> {
            if key > 100 {
                Err(format!("Key too large: {key}"))?;
            }
            Ok(context.items.get(&key).map(|c| (c, ItemRef)))
        }

        fn item_always(context: &OuterContext, key: i32) -> (&InnerContext, ItemRef) {
            context.items.get(&key).map(|c| (c, ItemRef)).unwrap()
        }
    }

    #[graphql_object(context = InnerContext)]
    impl ItemRef {
        fn value(context: &InnerContext) -> String {
            context.value.clone()
        }
    }

    #[tokio::test]
    async fn test_opt() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<OuterContext>::new(),
            EmptySubscription::<OuterContext>::new(),
        );
        let doc = r"{ first: itemOpt(key: 0) { value }, missing: itemOpt(key: 2) { value } }";
        let vars = graphql::vars! {};

        let ctx = OuterContext {
            items: vec![
                (
                    0,
                    InnerContext {
                        value: "First value".into(),
                    },
                ),
                (
                    1,
                    InnerContext {
                        value: "Second value".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &ctx)
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(
            result,
            graphql::value!({
                "first": {"value": "First value"},
                "missing": null,
            }),
        );
    }

    #[tokio::test]
    async fn test_res_success() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<OuterContext>::new(),
            EmptySubscription::<OuterContext>::new(),
        );
        let doc = r"{
            first: itemRes(key: 0) { value }
        }";
        let vars = graphql::vars! {};

        let ctx = OuterContext {
            items: vec![
                (
                    0,
                    InnerContext {
                        value: "First value".into(),
                    },
                ),
                (
                    1,
                    InnerContext {
                        value: "Second value".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &ctx)
            .await
            .expect("Execution failed");

        assert_eq!(errs, vec![]);

        println!("Result: {result:#?}");

        assert_eq!(result, graphql::value!({"first": {"value": "First value"}}));
    }

    #[tokio::test]
    async fn test_res_fail() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<OuterContext>::new(),
            EmptySubscription::<OuterContext>::new(),
        );
        let doc = r"{
            missing: itemRes(key: 2) { value }
        }";
        let vars = graphql::vars! {};

        let ctx = OuterContext {
            items: vec![
                (
                    0,
                    InnerContext {
                        value: "First value".into(),
                    },
                ),
                (
                    1,
                    InnerContext {
                        value: "Second value".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &ctx)
            .await
            .expect("Execution failed");

        assert_eq!(
            errs,
            vec![ExecutionError::new(
                SourcePosition::new(14, 1, 12),
                &["missing"],
                FieldError::new("Could not find key 2", graphql::value!(null)),
            )],
        );

        println!("Result: {result:#?}");

        assert_eq!(result, graphql::value!(null));
    }

    #[tokio::test]
    async fn test_res_opt() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<OuterContext>::new(),
            EmptySubscription::<OuterContext>::new(),
        );
        let doc = r"{
            first: itemResOpt(key: 0) { value }
            missing: itemResOpt(key: 2) { value }
            tooLarge: itemResOpt(key: 200) { value }
        }";
        let vars = graphql::vars! {};

        let ctx = OuterContext {
            items: vec![
                (
                    0,
                    InnerContext {
                        value: "First value".into(),
                    },
                ),
                (
                    1,
                    InnerContext {
                        value: "Second value".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &ctx)
            .await
            .expect("Execution failed");

        assert_eq!(
            errs,
            [ExecutionError::new(
                SourcePosition::new(112, 3, 12),
                &["tooLarge"],
                FieldError::new("Key too large: 200", graphql::value!(null)),
            )],
        );

        println!("Result: {result:#?}");

        assert_eq!(
            result,
            graphql::value!({
                "first": {"value": "First value"},
                "missing": null,
                "tooLarge": null,
            }),
        );
    }

    #[tokio::test]
    async fn test_always() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<OuterContext>::new(),
            EmptySubscription::<OuterContext>::new(),
        );
        let doc = r"{ first: itemAlways(key: 0) { value } }";
        let vars = graphql::vars! {};

        let ctx = OuterContext {
            items: vec![
                (
                    0,
                    InnerContext {
                        value: "First value".into(),
                    },
                ),
                (
                    1,
                    InnerContext {
                        value: "Second value".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };

        let (result, errs) = crate::execute(doc, None, &schema, &vars, &ctx)
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);

        println!("Result: {result:#?}");

        assert_eq!(result, graphql::value!({"first": {"value": "First value"}}));
    }
}

mod propagates_errors_to_nullable_fields {
    use crate::{
        executor::{ExecutionError, FieldError, FieldResult, IntoFieldError, PathSegment},
        graphql, graphql_object,
        parser::SourcePosition,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
        value::{ScalarValue, Value},
    };

    struct Schema;
    struct Inner;

    enum CustomError {
        NotFound,
    }

    impl<S> IntoFieldError<S> for CustomError
    where
        S: ScalarValue,
    {
        fn into_field_error(self) -> FieldError<S> {
            match self {
                CustomError::NotFound => {
                    let v: Value<S> = graphql::value!({
                        "type": "NOT_FOUND"
                    });
                    FieldError::new("Not Found", v)
                }
            }
        }
    }

    #[graphql_object]
    impl Schema {
        fn inner() -> Inner {
            Inner
        }
        fn inners() -> Vec<Inner> {
            (0..5).map(|_| Inner).collect()
        }
        fn nullable_inners() -> Vec<Option<Inner>> {
            (0..5).map(|_| Some(Inner)).collect()
        }
    }

    #[graphql_object]
    impl Inner {
        fn nullable_field() -> Option<Inner> {
            Some(Inner)
        }
        fn non_nullable_field() -> Inner {
            Inner
        }
        fn nullable_error_field() -> FieldResult<Option<&'static str>> {
            Err("Error for nullableErrorField")?
        }
        fn non_nullable_error_field() -> FieldResult<&'static str> {
            Err("Error for nonNullableErrorField")?
        }
        fn custom_error_field() -> Result<&'static str, CustomError> {
            Err(CustomError::NotFound)
        }
    }

    fn schema() -> RootNode<Schema, EmptyMutation, EmptySubscription> {
        RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        )
    }

    #[tokio::test]
    async fn nullable_first_level() {
        // language=GraphQL
        let doc = r"{ inner { nullableErrorField } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nullableErrorField": null}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(10, 0, 10),
                    &["inner", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_first_level_in_fragment() {
        // language=GraphQL
        let doc = r"
            { inner { ...Frag } }
            fragment Frag on Inner { nullableErrorField }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nullableErrorField": null}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(72, 2, 37),
                    &["inner", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_first_level_in_inline_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...{ nullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nullableErrorField": null}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(15, 0, 15),
                    &["inner", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_first_level_in_inline_typed_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...on Inner { nullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nullableErrorField": null}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(24, 0, 24),
                    &["inner", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_first_level() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableErrorField } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(10, 0, 10),
                    &["inner", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_first_level_in_fragment() {
        // language=GraphQL
        let doc = r"
            { inner { ...Frag } }
            fragment Frag on Inner { nonNullableErrorField }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(72, 2, 37),
                    &["inner", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_first_level_in_inline_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...{ nonNullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(15, 0, 15),
                    &["inner", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_first_level_in_inline_typed_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...on Inner { nonNullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(24, 0, 24),
                    &["inner", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn custom_error_first_level() {
        // language=GraphQL
        let doc = r"{ inner { customErrorField } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(10, 0, 10),
                    &["inner", "customErrorField"],
                    FieldError::new("Not Found", graphql::value!({"type": "NOT_FOUND"})),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { nullableField { nonNullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(26, 0, 26),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_nested_level_in_fragment() {
        // language=GraphQL
        let doc = r"
            { inner { nullableField { ...Frag } } }
            fragment Frag on Inner { nonNullableErrorField }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(90, 2, 37),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_nested_level_in_inline_fragment() {
        // language=GraphQL
        let doc = r"{ inner { nullableField { ...{ nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(31, 0, 31),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_nested_level_in_inline_typed_fragment() {
        // language=GraphQL
        let doc = r"{ inner { nullableField { ...on Inner { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(40, 0, 40),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_fragment_nested_level() {
        // language=GraphQL
        let doc = r"
            { inner { ...Frag } }
            fragment Frag on Inner { nullableField { nonNullableErrorField } }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(88, 2, 53),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_inline_fragment_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { ...{ nullableField { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(31, 0, 31),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_inline_typed_fragment_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { ...on Inner { nullableField { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!({"inner": {"nullableField": null}}),);

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(40, 0, 40),
                    &["inner", "nullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { nonNullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(29, 0, 29),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_nested_level_in_fragment() {
        // language=GraphQL
        let doc = r"
            { inner { nonNullableField { ...Frag } } }
            fragment Frag on Inner { nonNullableErrorField }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(93, 2, 37),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_nested_level_in_inline_fragment() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { ...{ nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(34, 0, 34),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_nested_level_in_inline_typed_fragment() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { ...on Inner { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(43, 0, 43),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_in_fragment_nested_level() {
        // language=GraphQL
        let doc = r"
            { inner { ...Frag } }
            fragment Frag on Inner { nonNullableField { nonNullableErrorField } }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(91, 2, 56),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_in_inline_fragment_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { ...{ nonNullableField { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(34, 0, 34),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_nullable_in_inline_typed_fragment_nested_level() {
        // language=GraphQL
        let doc = r"{ inner { ...on Inner { nonNullableField { nonNullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(43, 0, 43),
                    &["inner", "nonNullableField", "nonNullableErrorField"],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_innermost() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { nullableErrorField } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(29, 0, 29),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_innermost_in_fragment() {
        // language=GraphQL
        let doc = r"
            { inner { ...Frag } }
            fragment Frag on Inner { nonNullableField { nullableErrorField } }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(91, 2, 56),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_innermost_in_inline_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...{ nonNullableField { nullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(34, 0, 34),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_innermost_in_inline_typed_fragment() {
        // language=GraphQL
        let doc = r"{ inner { ...on Inner { nonNullableField { nullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(43, 0, 43),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_fragment_innermost() {
        // language=GraphQL
        let doc = r"
            { inner { nonNullableField { ...Frag } } }
            fragment Frag on Inner { nullableErrorField }
        ";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(93, 2, 37),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_inline_fragment_innermost() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { ...{ nullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(34, 0, 34),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn nullable_in_inline_typed_fragment_innermost() {
        // language=GraphQL
        let doc = r"{ inner { nonNullableField { ...on Inner { nullableErrorField } } } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"inner": {"nonNullableField": {"nullableErrorField": null}}}),
            );

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(43, 0, 43),
                    &["inner", "nonNullableField", "nullableErrorField"],
                    FieldError::new("Error for nullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_null_list() {
        // language=GraphQL
        let doc = r"{ inners { nonNullableErrorField } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(result, graphql::value!(null));

            assert_eq!(
                errs,
                vec![ExecutionError::new(
                    SourcePosition::new(11, 0, 11),
                    [
                        PathSegment::from("inners"),
                        0.into(),
                        "nonNullableErrorField".into(),
                    ],
                    FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                )],
            );
        }
    }

    #[tokio::test]
    async fn non_null_list_of_nullable() {
        // language=GraphQL
        let doc = r"{ nullableInners { nonNullableErrorField } }";

        for (result, errs) in [
            crate::execute(doc, None, &schema(), &graphql::vars! {}, &())
                .await
                .expect("async execution failed"),
            crate::execute_sync(doc, None, &schema(), &graphql::vars! {}, &())
                .expect("sync execution failed"),
        ] {
            println!("Result: {result:#?}");

            assert_eq!(
                result,
                graphql::value!({"nullableInners": [null, null, null, null, null]}),
            );

            assert_eq!(
                errs,
                vec![
                    ExecutionError::new(
                        SourcePosition::new(19, 0, 19),
                        [
                            PathSegment::from("nullableInners"),
                            0.into(),
                            "nonNullableErrorField".into(),
                        ],
                        FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                    ),
                    ExecutionError::new(
                        SourcePosition::new(19, 0, 19),
                        [
                            PathSegment::from("nullableInners"),
                            1.into(),
                            "nonNullableErrorField".into(),
                        ],
                        FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                    ),
                    ExecutionError::new(
                        SourcePosition::new(19, 0, 19),
                        [
                            PathSegment::from("nullableInners"),
                            2.into(),
                            "nonNullableErrorField".into(),
                        ],
                        FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                    ),
                    ExecutionError::new(
                        SourcePosition::new(19, 0, 19),
                        [
                            PathSegment::from("nullableInners"),
                            3.into(),
                            "nonNullableErrorField".into(),
                        ],
                        FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                    ),
                    ExecutionError::new(
                        SourcePosition::new(19, 0, 19),
                        [
                            PathSegment::from("nullableInners"),
                            4.into(),
                            "nonNullableErrorField".into(),
                        ],
                        FieldError::new("Error for nonNullableErrorField", graphql::value!(null)),
                    ),
                ],
            );
        }
    }
}

mod named_operations {
    use crate::{
        GraphQLError, graphql, graphql_object,
        schema::model::RootNode,
        types::scalars::{EmptyMutation, EmptySubscription},
    };

    struct Schema;

    #[graphql_object]
    impl Schema {
        fn a(p: Option<String>) -> &'static str {
            drop(p);
            "b"
        }
    }

    #[tokio::test]
    async fn uses_inline_operation_if_no_name_provided() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"{ a }";
        let vars = graphql::vars! {};

        let (res, errs) = crate::execute(doc, None, &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);
        assert_eq!(res, graphql::value!({"a": "b"}));
    }

    #[tokio::test]
    async fn uses_only_named_operation() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"query Example { a }";
        let vars = graphql::vars! {};

        let (res, errs) = crate::execute(doc, None, &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);
        assert_eq!(res, graphql::value!({"a": "b"}));
    }

    #[tokio::test]
    async fn uses_named_operation_if_name_provided() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc =
            r"query Example($p: String!) { first: a(p: $p) } query OtherExample { second: a }";
        let vars = graphql::vars! {};

        let (res, errs) = crate::execute(doc, Some("OtherExample"), &schema, &vars, &())
            .await
            .expect("Execution failed");

        assert_eq!(errs, []);
        assert_eq!(res, graphql::value!({"second": "b"}));
    }

    #[tokio::test]
    async fn error_if_multiple_operations_provided_but_no_name() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"query Example { first: a } query OtherExample { second: a }";
        let vars = graphql::vars! {};

        let err = crate::execute(doc, None, &schema, &vars, &())
            .await
            .unwrap_err();

        assert_eq!(err, GraphQLError::MultipleOperationsProvided);
    }

    #[tokio::test]
    async fn error_if_unknown_operation_name_provided() {
        let schema = RootNode::new(
            Schema,
            EmptyMutation::<()>::new(),
            EmptySubscription::<()>::new(),
        );
        let doc = r"query Example { first: a } query OtherExample { second: a }";
        let vars = graphql::vars! {};

        let err = crate::execute(doc, Some("UnknownExample"), &schema, &vars, &())
            .await
            .unwrap_err();

        assert_eq!(err, GraphQLError::UnknownOperationName);
    }
}
