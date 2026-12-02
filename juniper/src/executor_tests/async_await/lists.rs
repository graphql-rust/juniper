//! Resolution of lists with pending and ready items during asynchronous execution.

use crate::{
    EmptyMutation, EmptySubscription, FieldError, FieldResult, RootNode, graphql, graphql_object,
};

/// List item. The `value` of an item with an even number is pending once before it resolves.
struct Item(i32);

#[graphql_object]
impl Item {
    async fn value(&self, fail: Option<i32>) -> FieldResult<i32> {
        if self.0 % 2 == 0 {
            tokio::task::yield_now().await;
        }
        if fail == Some(self.0) {
            return Err(FieldError::from("failed"));
        }
        Ok(self.0)
    }
}

struct Query;

#[graphql_object]
impl Query {
    async fn items(count: i32) -> Vec<Item> {
        (0..count).map(Item).collect()
    }
}

#[tokio::test]
async fn keeps_order_of_pending_and_ready_items() {
    let schema = RootNode::new(Query, EmptyMutation::new(), EmptySubscription::new());

    let (value, errors) = crate::execute(
        "{ items(count: 5) { value } }",
        None,
        &schema,
        &graphql::vars! {},
        &(),
    )
    .await
    .unwrap();

    assert_eq!(errors, []);
    assert_eq!(
        value,
        graphql::value!({"items": [
            {"value": 0},
            {"value": 1},
            {"value": 2},
            {"value": 3},
            {"value": 4},
        ]}),
    );
}

mod null_item {
    use itertools::Itertools as _;

    use super::Query;
    use crate::{EmptyMutation, EmptySubscription, RootNode, Value, graphql};

    async fn execute_failing_at(item: i32) -> (Value, Vec<String>) {
        let schema = RootNode::new(Query, EmptyMutation::new(), EmptySubscription::new());
        let document = format!("{{ items(count: 5) {{ value(fail: {item}) }} }}");
        let (value, errors) = crate::execute(&document, None, &schema, &graphql::vars! {}, &())
            .await
            .unwrap();
        let errors = errors
            .iter()
            .map(|e| format!("{}: {}", e.path().iter().format("."), e.error().message()))
            .collect();
        (value, errors)
    }

    #[tokio::test]
    async fn from_ready_item_makes_list_null() {
        let (value, errors) = execute_failing_at(1).await;

        assert_eq!(value, graphql::value!(null));
        assert_eq!(errors, ["items.1.value: failed"]);
    }

    #[tokio::test]
    async fn from_pending_item_makes_list_null() {
        let (value, errors) = execute_failing_at(2).await;

        assert_eq!(value, graphql::value!(null));
        assert_eq!(errors, ["items.2.value: failed"]);
    }
}

mod nullable_items_and_nested_async {
    use crate::{
        EmptyMutation, EmptySubscription, FieldError, FieldResult, PathSegment, RootNode, graphql,
        graphql_object,
    };

    struct AsyncItem(i32);

    #[graphql_object]
    impl AsyncItem {
        fn id(&self) -> i32 {
            self.0
        }

        async fn nullable_value(&self, fail_indices: Vec<i32>) -> FieldResult<Option<i32>> {
            if self.0 % 2 == 0 {
                tokio::task::yield_now().await;
            }
            if fail_indices.contains(&self.0) {
                return Err(FieldError::from("async failure"));
            }
            Ok(Some(self.0))
        }

        async fn required_value(&self, fail_indices: Vec<i32>) -> FieldResult<i32> {
            if self.0 % 2 == 0 {
                tokio::task::yield_now().await;
            }
            if fail_indices.contains(&self.0) {
                return Err(FieldError::from("async failure"));
            }
            Ok(self.0)
        }
    }

    struct AsyncQuery;

    #[graphql_object]
    impl AsyncQuery {
        async fn items(count: i32) -> Vec<Option<AsyncItem>> {
            (0..count).map(|i| Some(AsyncItem(i))).collect()
        }

        async fn nested_nullable_outer() -> Vec<Option<Vec<AsyncItem>>> {
            vec![
                Some(vec![AsyncItem(0), AsyncItem(1)]),
                Some(vec![AsyncItem(2), AsyncItem(3)]),
            ]
        }

        async fn nested_nullable_inner() -> Vec<Vec<Option<AsyncItem>>> {
            vec![
                vec![Some(AsyncItem(0)), Some(AsyncItem(1))],
                vec![Some(AsyncItem(2)), Some(AsyncItem(3))],
            ]
        }
    }

    #[tokio::test]
    async fn sorts_concurrent_list_errors_by_numeric_index() {
        let schema = RootNode::new(AsyncQuery, EmptyMutation::new(), EmptySubscription::new());
        let doc = "{ items(count: 12) { id nullableValue(failIndices: [0, 2, 10]) } }";

        let (value, errors) = crate::execute(doc, None, &schema, &graphql::vars! {}, &())
            .await
            .unwrap();

        let paths: Vec<&[PathSegment]> = errors.iter().map(|e| e.path()).collect();
        assert_eq!(
            paths,
            [
                &[PathSegment::from("items"), 0.into(), "nullableValue".into(),][..],
                &[PathSegment::from("items"), 2.into(), "nullableValue".into(),][..],
                &[
                    PathSegment::from("items"),
                    10.into(),
                    "nullableValue".into(),
                ][..],
            ],
        );
        assert_eq!(
            value,
            graphql::value!({
                "items": [
                    {"id": 0, "nullableValue": null},
                    {"id": 1, "nullableValue": 1},
                    {"id": 2, "nullableValue": null},
                    {"id": 3, "nullableValue": 3},
                    {"id": 4, "nullableValue": 4},
                    {"id": 5, "nullableValue": 5},
                    {"id": 6, "nullableValue": 6},
                    {"id": 7, "nullableValue": 7},
                    {"id": 8, "nullableValue": 8},
                    {"id": 9, "nullableValue": 9},
                    {"id": 10, "nullableValue": null},
                    {"id": 11, "nullableValue": 11},
                ]
            }),
        );
    }

    #[tokio::test]
    async fn nested_async_lists_propagate_null_and_preserve_indices() {
        let schema = RootNode::new(AsyncQuery, EmptyMutation::new(), EmptySubscription::new());

        let (val_outer, errs_outer) = crate::execute(
            "{ nestedNullableOuter { requiredValue(failIndices: [2]) } }",
            None,
            &schema,
            &graphql::vars! {},
            &(),
        )
        .await
        .unwrap();

        assert_eq!(
            val_outer,
            graphql::value!({
                "nestedNullableOuter": [
                    [{"requiredValue": 0}, {"requiredValue": 1}],
                    null,
                ]
            }),
        );
        assert_eq!(errs_outer.len(), 1);
        assert_eq!(
            errs_outer[0].path(),
            [
                PathSegment::from("nestedNullableOuter"),
                1.into(),
                0.into(),
                "requiredValue".into(),
            ],
        );

        let (val_inner, errs_inner) = crate::execute(
            "{ nestedNullableInner { requiredValue(failIndices: [2]) } }",
            None,
            &schema,
            &graphql::vars! {},
            &(),
        )
        .await
        .unwrap();

        assert_eq!(
            val_inner,
            graphql::value!({
                "nestedNullableInner": [
                    [{"requiredValue": 0}, {"requiredValue": 1}],
                    [null, {"requiredValue": 3}],
                ]
            }),
        );
        assert_eq!(errs_inner.len(), 1);
        assert_eq!(
            errs_inner[0].path(),
            [
                PathSegment::from("nestedNullableInner"),
                1.into(),
                0.into(),
                "requiredValue".into(),
            ],
        );
    }
}
