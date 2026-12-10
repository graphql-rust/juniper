`juniper` changelog
===================

All user visible changes to `juniper` crate will be documented in this file. This project uses [Semantic Versioning 2.0.0].




## master

[Diff](/../../compare/juniper-v0.18.0...master)

### BC Breaks

- Made `executor::FieldPath` private. ([#1415])
- Changed the field names of `Object` from `String` to `ArcStr`: ([#1416])
    - `Object::add_field()` takes a name of any type that converts into `ArcStr`.
    - `Object::iter()`, `Object::iter_mut()`, and the `IntoIterator` implementation of `Object` return `ArcStr` names.
- Added private fields to `meta::Field`, `meta::ObjectMeta`, `meta::InterfaceMeta`, and `meta::UnionMeta`. Only their constructors can create them now. ([#1417], [#1419])
- Changed the `Arguments::new()` method to take a `VecMap` instead of an `IndexMap`. ([#1417])
- Changed `GraphQLValueAsync::resolve_field_async()` to take its `arguments` and `executor` by value. ([#1418])
- Asynchronous execution calls `GraphQLValue::resolve()` instead of `GraphQLValueAsync::resolve_async()` for values of scalars, enums, and types that resolve without awaiting. ([#1419])
- Changed `DefaultScalarValue::String` to contain a `CompactString` instead of a `String`. ([#1420])

### Added

- `meta::Field::synchronous()` method. It marks a field with a synchronous resolver, so asynchronous execution resolves the field without a future. ([#1419])
- `Clone` and `Copy` implementations for `Executor`. ([#1418])

### Changed

- Asynchronous execution resolves a field without futures if the resolver of the field and all resolvers below it are synchronous. The macros mark all fields without an `async` resolver as synchronous. ([#1419])
- Sped up execution. On the operations of the `juniper_benchmarks` crate, synchronous execution takes 17 to 69% less time than in 0.18.0, and asynchronous execution takes 20 to 87% less time. ([#1415], [#1416], [#1417], [#1418], [#1419])
- Made the `GraphQLValue` and `GraphQLValueAsync` implementations for `&T`, `Box<T>`, and `Arc<T>` forward all methods to `T`, including `concrete_type_name()`, `resolve_field_async()`, and `resolve_into_type_async()`. ([#TODO])
- Reduced the code that the compiler generates for every GraphQL type, so schemas compile faster: ([#TODO])
    - The executor resolves the selection sets of objects through trait objects.
    - The executor collects the items of lists without depending on the item type.

### Fixed

- Incorrect order of a `__typename` field after a pending field in asynchronous execution. ([#1418])

[#1415]: /../../pull/1415
[#1416]: /../../pull/1416
[#1417]: /../../pull/1417
[#1418]: /../../pull/1418
[#1419]: /../../pull/1419
[#1420]: /../../pull/1420
[#TODO]: /../../pull/TODO




## [0.18.0] · 2026-10-30
[0.18.0]: /../../tree/juniper-v0.18.0/juniper

[Diff](/../../compare/juniper-v0.17.2...juniper-v0.18.0) | [Milestone](/../../milestone/9)

### BC Breaks

- [September 2025] GraphQL spec: ([#1347])
    - Made `includeDeprecated` argument of `__Type.fields`, `__Type.enumValues`, `__Type.inputFields`, `__Field.args` and `__Directive.args` fields non-`Null`. ([#1348], [graphql/graphql-spec#1142])
    - Made `@deprecated(reason:)` argument non-`Null`. ([#1348], [graphql/graphql-spec#1040])
    - Added `description` field to `ast::Operation`, `ast::Fragment` and `ast::VariableDefinition`. ([#1349], [graphql/graphql-spec#1170])
    - Renamed `ast::VariableDefinitions` to `ast::VariablesDefinition`: ([#1353], [graphql/graphql-spec#916])
        - Renamed `ast::Operation::variable_definitions` field to `variables_definition`.
- Changed `ScalarToken::String` to contain raw quoted and escaped `StringLiteral` (was unquoted but escaped string before). ([#1349])
- Added `LexerError::UnterminatedBlockString` variant. ([#1349])
- Fixed `ValuesStream` to return batch of `ExecutionError`s instead of a single one. ([#1371])
- Added `GraphQLError::NotSupported` variant. ([#1378])
- Upgraded [`compact_str` crate] integration to [0.10 version](https://github.com/ParkMyCar/compact_str/blob/v0.10.0/CHANGELOG.md#0100). ([#1387])
- Limited documents to 64 levels of nesting, 15,000 tokens, and 15,000 fields by default. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])
- Added `ParseError::DepthLimitExceeded`, `ParseError::TokenLimitExceeded`, and `ParseError::FieldLimitExceeded` variants. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])
- Limited validation of overlapping fields to 100,000 field comparisons and 100 reported conflicts. ([GHSA-36rq-8957-mjrx])
- Removed `executor::execute_validated_query()`, `executor::execute_validated_query_async()`, `executor::resolve_validated_subscription()`, and `executor::get_operation()` functions. `ValidatedOperation` replaces them. ([#1392])

### Added

- [September 2025] GraphQL spec: ([#1347])
    - `@oneOf` input objects: ([#1354], [#1062], [#1055], [graphql/graphql-spec#825])
        - `@oneOf` built-in directive.
        - `__Type.isOneOf` field. ([#1348])
        - `schema::meta::InputObjectMeta::is_one_of` field.
        - `enum`s support to `#[derive(GraphQLInputObject)]` macro.
    - `SCHEMA`, `OBJECT`, `ARGUMENT_DEFINITION`, `INTERFACE`, `UNION`, `ENUM`, `INPUT_OBJECT` and `INPUT_FIELD_DEFINITION` values to `__DirectiveLocation` enum. ([#1348])
    - Arguments and input object fields deprecation: ([#1348], [#864], [graphql/graphql-spec#525], [graphql/graphql-spec#805])
        - Placing `#[graphql(deprecated)]` and `#[deprecated]` attributes on struct fields in `#[derive(GraphQLInputObject)]` macro.
        - Placing `#[graphql(deprecated)]` attribute on method arguments in `#[graphql_object]` and `#[graphql_interface]` macros.
        - Placing `@deprecated` directive on arguments and input object fields.
        - `includeDeprecated` argument to `__Type.inputFields`, `__Field.args` and `__Directive.args` fields.
        - `__InputValue.isDeprecated` and `__InputValue.deprecationReason` fields.
        - `schema::meta::Argument::deprecation_status` field.
    - Support for variable-length escaped Unicode characters (e.g. `\u{110000}`) in strings. ([#1349], [graphql/graphql-spec#849], [graphql/graphql-spec#687])
    - Full Unicode range support. ([#1349], [graphql/graphql-spec#849], [graphql/graphql-spec#687])
    - Support parsing descriptions on operations, fragments and variable definitions. ([#1349], [graphql/graphql-spec#1170])
- Support for [block strings][0180-1]. ([#1349])
- Support of `#[graphql(rename_all = "snake_case")]` attribute in macros. ([#1354])
- [`ruint` crate] integration behind `ruint` [Cargo feature]: ([#1355], [#1350])
    - `ruint::aliases::U8` as `U8` scalar.
    - `ruint::aliases::U16` as `U16` scalar.
    - `ruint::aliases::U32` as `U32` scalar.
    - `ruint::aliases::U64` as `U64` scalar.
    - `ruint::aliases::U128` as `U128` scalar.
    - `ruint::aliases::U256` as `U256` scalar.
    - `integrations::ruint::uint_scalar` module for declaring custom-sized `ruint::Uint` scalars.
- `RootNode::limit_depth()`, `RootNode::limit_tokens()`, and `RootNode::limit_fields()` methods. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])
- `ValidatedOperation` type to parse and validate a document once and to execute its operation later. ([#1392], [#726])

### Changed

- [September 2025] GraphQL spec: ([#1347])
    - Canonical introspection query to [16.11.0 version of GraphQL.js](https://github.com/graphql/graphql-js/blob/v16.11.0/src/utilities/getIntrospectionQuery.ts#L75). ([#1348])
- Upgraded [GraphiQL] to [5.4.0 version](https://github.com/graphql/graphiql/blob/graphiql%405.4.0/packages/graphiql/CHANGELOG.md#540). ([#1361], [#1377], [#1380], [#1393], [#1394])

### Fixed

- Incorrect `__Type.specifiedByUrl` field to `__Type.specifiedByURL`. ([#1348])
- Missing `@specifiedBy(url:)` directive in [SDL] generated by `RootNode::as_sdl()` and `RootNode::as_document()` methods. ([#1348])
- Incorrect double escaping in `ScalarToken::String` `Display`ing. ([#1349])
- Memory leak caused by incorrect error handling in `#[graphql_subscription]` macro expansion. ([#1371])
- Incorrect rejection of default values on non-`Null` variables. ([#1376])
- Executing a `mutation` against a schema without a mutation type (e.g. `EmptyMutation`), or a `subscription` against one without a subscription type (e.g. `EmptySubscription`), now returns a `GraphQLError::NotSupported` error rather than panicking. ([#1378])
- Stack overflow on deeply nested selection sets, input values, list types, and fragment spreads. ([GHSA-34cw-x8g7-rcv5])
- Quadratic parsing time in the number of tokens. ([GHSA-36rq-8957-mjrx])
- Exponential validation time of fragments that spread the same fragment through many paths. ([GHSA-36rq-8957-mjrx])
- Exponential execution time of fragments that spread the same fragment more than once. ([GHSA-36rq-8957-mjrx])
- Quadratic validation time and memory of fields with the same response name. ([GHSA-36rq-8957-mjrx])
- Incorrect non-nullable type of `__type` introspection field. A query for an unknown type now returns `{"__type": null}` instead of `null` data. ([#1402])
- Missing execution errors for null values returned from non-`Null` fields. ([#1397])
- Concurrent execution of `mutation` root fields in asynchronous execution. ([#1407], [#1398])

[#726]: /../../issues/726
[#864]: /../../issues/864
[#1055]: /../../issues/1055
[#1062]: /../../issues/1062
[#1347]: /../../issues/1347
[#1348]: /../../pull/1348
[#1349]: /../../pull/1349
[#1350]: /../../issues/1350
[#1353]: /../../pull/1353
[#1354]: /../../pull/1354
[#1355]: /../../pull/1355
[#1361]: /../../pull/1361
[#1371]: /../../pull/1371
[#1376]: /../../pull/1376
[#1377]: /../../pull/1377
[#1378]: /../../pull/1378
[#1380]: /../../pull/1380
[#1387]: /../../pull/1387
[#1392]: /../../pull/1392
[#1393]: /../../pull/1393
[#1394]: /../../pull/1394
[#1397]: /../../pull/1397
[#1398]: /../../issues/1398
[#1402]: /../../pull/1402
[#1407]: /../../pull/1407
[GHSA-34cw-x8g7-rcv5]: /../../security/advisories/GHSA-34cw-x8g7-rcv5
[GHSA-36rq-8957-mjrx]: /../../security/advisories/GHSA-36rq-8957-mjrx
[graphql/graphql-spec#525]: https://github.com/graphql/graphql-spec/pull/525
[graphql/graphql-spec#687]: https://github.com/graphql/graphql-spec/issues/687
[graphql/graphql-spec#805]: https://github.com/graphql/graphql-spec/pull/805
[graphql/graphql-spec#825]: https://github.com/graphql/graphql-spec/pull/825
[graphql/graphql-spec#849]: https://github.com/graphql/graphql-spec/pull/849
[graphql/graphql-spec#916]: https://github.com/graphql/graphql-spec/pull/916
[graphql/graphql-spec#1040]: https://github.com/graphql/graphql-spec/pull/1040
[graphql/graphql-spec#1142]: https://github.com/graphql/graphql-spec/pull/1142
[graphql/graphql-spec#1170]: https://github.com/graphql/graphql-spec/pull/1170
[0180-1]: https://spec.graphql.org/September2025/#sec-String-Value.Block-Strings




## [0.17.2] · 2026-10-28
[0.17.2]: /../../tree/juniper-v0.17.2/juniper

[Diff](/../../compare/juniper-v0.17.1...juniper-v0.17.2)

### BC Breaks

- Limited documents to 64 levels of nesting, 15,000 tokens, and 15,000 fields by default. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])
- Limited validation of overlapping fields to 100,000 field comparisons and 100 reported conflicts. ([GHSA-36rq-8957-mjrx])
- Added `ParseError::DepthLimitExceeded`, `ParseError::TokenLimitExceeded`, and `ParseError::FieldLimitExceeded` variants. Exhaustive `match`es on `ParseError` need a new arm. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])

### Added

- `RootNode::limit_depth()`, `RootNode::limit_tokens()`, and `RootNode::limit_fields()` methods. ([GHSA-34cw-x8g7-rcv5], [GHSA-36rq-8957-mjrx])

### Fixed

- Stack overflow on deeply nested selection sets, input values, list types, and fragment spreads. ([GHSA-34cw-x8g7-rcv5])
- Quadratic parsing time in the number of tokens. ([GHSA-36rq-8957-mjrx])
- Exponential validation time of fragments that spread the same fragment through many paths. ([GHSA-36rq-8957-mjrx])
- Exponential execution time of fragments that spread the same fragment more than once. ([GHSA-36rq-8957-mjrx])
- Quadratic validation time and memory of fields with the same response name. ([GHSA-36rq-8957-mjrx])




## [0.17.1] · 2026-01-26
[0.17.1]: /../../tree/juniper-v0.17.1/juniper

[Diff](/../../compare/juniper-v0.17.0...juniper-v0.17.1)

### Fixed

- Redundant code generated by `macros::reflect` expansions. ([7416ca5f])

[7416ca5f]: /../../commit/7416ca5fc0059e830101c6c149a7a5b116a4cd54




## [0.17.0] · 2025-09-08
[0.17.0]: /../../tree/juniper-v0.17.0/juniper

[Diff](/../../compare/juniper-v0.16.2...juniper-v0.17.0) | [Milestone](/../../milestone/7)

### BC Breaks

- Upgraded [`chrono-tz` crate] integration to [0.10 version](https://github.com/chronotope/chrono-tz/releases/tag/v0.10.0). ([#1252], [#1284])
- Upgraded [`bson` crate] integration to [3.0 version](https://github.com/mongodb/bson-rust/releases/tag/v3.0.0). ([#1346])
- Bumped up [MSRV] to 1.85. ([#1272], [1b1fc618])
- Corrected compliance with newer [graphql-scalars.dev] specs: ([#1275], [#1277])
    - Switched `LocalDateTime` scalars to `yyyy-MM-ddTHH:mm:ss` format in types:
        - `chrono::NaiveDateTime`.
        - `time::PrimitiveDateTime`.
    - Switched from `Date` scalar to `LocalDate` scalar in types:
        - `chrono::NaiveDate`.
        - `time::Date`.
    - Switched from `UtcDateTime` scalar to `DateTime` scalar in types:
        - `bson::DateTime`.
    - Corrected `TimeZone` scalar in types:
        - `chrono_tz::Tz`.
    - Renamed `Url` scalar to `URL` in types:
        - `url::Url`.
    - Renamed `Uuid` scalar to `UUID` in types:
        - `uuid::Uuid`.
    - Renamed `ObjectId` scalar to `ObjectID` in types: ([#1277])
        - `bson::oid::ObjectId`.
- Optimized schema implementation with [`arcstr` crate]: ([#1247], [#819])
    - `ast::Type`: 
        - Removed lifetime parameters.
        - Made it generic over string type.
        - Remade as a struct with methods: ([#1322])
            - Added `modifier()` and `modifiers()` methods returning `TypeModifier`.
            - Added `is_list()` method.
            - Added `wrap_list()` and `wrap_non_null()` methods.
            - Added `nullable()` constructor.
            - Added `BorrowedType` representation.
    - `MetaType`:
        - Removed lifetime parameters.
        - Made `name()`, `description()` and `specified_by_url()` methods returning `ArcStr`.
    - `EnumMeta`, `InputObjectMeta`, `InterfaceMeta`, `ListMeta`, `NullableMeta`, `ObjectMeta`, `PlaceholderMeta`, `ScalarMeta` and `UnionMeta`:
        - Removed lifetime parameters.
    - `meta::Field` and `meta::Argument`:
        - Removed lifetime parameters.
    - `meta::EnumValue`:
        - Made `name` and `description` fields using `ArcStr`.
    - `DeprecationStatus`:
        - Made `Deprecated` variant using `ArcStr`.
        - Made `reason()` method returning `ArcStr`.
    - `DirectiveType`:
        - Removed lifetime parameters.
        - Made `name` and `description` fields using `ArcStr`.
    - `SchemaType`: 
        - Removed lifetime parameters.
    - `RootNode`:
        - Removed lifetime parameters.
    - `Registry`:
        - Removed lifetime parameters.
    - `types::Name` and `types::NameParseError`:
        - Made fields using `ArcStr` instead of `String`.
        - Replaced `FromStr` impl of `types::Name` with `new()` constructor.
    - `GraphQLType`:
        - Made `name()` method returning `ArcStr`.
    - `GraphQLValue`:
        - Made `type_name()` method returning `ArcStr`.
- Switched `ParseError::UnexpectedToken` to `compact_str::CompactString` instead of `smartstring::SmartString`. ([20609366])
- Replaced `Value`'s `From` implementations with `IntoValue` ones. ([#1324])
- Replaced `InputValue`'s `From` implementations with `IntoInputValue` ones. ([#1324])
- `Value` enum: ([#1327])
    - Removed `as_float_value()`, `as_string_value()` and `as_scalar_value()` methods (use `as_scalar()` method and then `ScalarValue` methods instead).
- `InputValue` enum: ([#1327])
    - Removed `as_float_value()`, `as_int_value()`, `as_string_value()` and `as_scalar_value()` methods (use `as_scalar()` method and then `ScalarValue` methods instead).
- `ScalarValue` trait:
    - Switched from `From` conversions to `TryToPrimitive` and `FromScalarValue` conversions. ([#1327], [#1329])
    - Made to require `TryToPrimitive` conversions for `bool`, `f64`, `i32`, `String` and `&str` types (could be derived with `#[value(<conversion>)]` attributes of `#[derive(ScalarValue)]` macro). ([#1327], [#1329])
    - Made to require `TryInto<String>` conversion (could be derived with `derive_more::TryInto`). ([#1327])
    - Made `is_type()` method required and to accept `Any` type. ([#1327])
    - Renamed `as_bool()` method as `try_to_bool()` and made it defined by default as `TryToPrimitive<bool>` alias. ([#1327])
    - Renamed `as_float()` method as `try_to_float()` and made it defined by default as `TryToPrimitive<f64>` alias. ([#1327])
    - Renamed `as_int()` method as `try_to_int()` and made it defined by default as `TryToPrimitive<i32>` alias. ([#1327])
    - Renamed `as_string()` method as `try_to_string()` and made it defined by default as `TryToPrimitive<String>` alias. ([#1327])
    - Renamed `as_str()` method as `try_as_str()` and made it defined by default as `TryToPrimitive<&str>` alias. ([#1327])
    - Renamed `into_string()` method as `try_into_string()` and made it defined by default as `TryInto<String>` alias. ([#1327])
    - Required new `downcast_type::<T>()` method (could be derived with `#[derive(ScalarValue)]` macro). ([#1329])
- `#[derive(ScalarValue)]` macro: ([#1327])
    - Renamed `#[value(as_bool)]` attribute as `#[value(to_bool)]`.
    - Renamed `#[value(as_float)]` attribute as `#[value(to_float)]`.
    - Renamed `#[value(as_int)]` attribute as `#[value(to_int)]`.
    - Renamed `#[value(as_string)]` attribute as `#[value(to_string)]`.
    - Removed `#[value(into_string)]` attribute.
    - Removed `#[value(allow_missing_attributes)]` attribute (now attributes can always be omitted).
    - `From` and `Display` implementations are not derived anymore (recommended way is to use [`derive_more` crate] for this).
- `#[derive(GraphQLScalar)]` and `#[graphql_scalar]` macros:
    - Made provided `from_input()` function to accept `ScalarValue` (or anything `FromScalarValue`-convertible) directly instead of `InputValue`. ([#1327])
    - Made provided `to_output()` function to return `ScalarValue` directly instead of `Value`. ([#1330])
- Removed `LocalBoxFuture` usage from `http::tests::WsIntegration` trait. ([4b14c015])

### Added

- [`jiff` crate] integration behind `jiff` [Cargo feature]: ([#1271], [#1278], [#1270], [#1311])
    - `jiff::civil::Date` as `LocalDate` scalar.
    - `jiff::civil::Time` as `LocalTime` scalar.
    - `jiff::civil::DateTime` as `LocalDateTime` scalar. ([#1275])
    - `jiff::Timestamp` as `DateTime` scalar.
    - `jiff::Zoned` as `ZonedDateTime` scalar.
    - `jiff::tz::TimeZone` as `TimeZoneOrUtcOffset` and `TimeZone` scalars.
    - `jiff::tz::Offset` as `UtcOffset` scalar.
    - `jiff::Span` as `Duration` scalar.
- `http::GraphQLResponse::into_result()` method. ([#1293])
- `String` scalar implementation for `arcstr::ArcStr`. ([#1247])
- `String` scalar implementation for `compact_str::CompactString`. ([20609366])
- `IntoValue` and `IntoInputValue` conversion traits allowing to work around orphan rules with custom `ScalarValue`. ([#1324])
- `FromScalarValue` conversion trait. ([#1329])
- `TryToPrimitive` conversion trait aiding `ScalarValue` trait. ([#1327], [#1329])
- `ToScalarValue` conversion trait. ([#1330])
- `ScalarValue` trait:
    - `from_displayable()` and `from_displayable_non_static()` methods allowing to specialize `ScalarValue` conversion from/for custom string types. ([#1324], [#1330], [#819])
    - `try_to::<T>()` method defined by default as `FromScalarValue<T>` alias. ([#1327], [#1329])
- `#[derive(ScalarValue)]` macro:
    - Support of top-level `#[value(from_displayable_with = ...)]` attribute. ([#1324])
    - Support of top-level `#[value(from_displayable_non_static_with = ...)]` attribute. ([#1330])
- `#[derive(GraphQLScalar)]` and `#[graphql_scalar]` macros:
    - Support for specifying concrete types as input argument in provided `from_input()` function. ([#1327])
    - Support for non-`Result` return type in provided `from_input()` function. ([#1327])
    - `Scalar` transparent wrapper for aiding type inference in `from_input()` function when input argument is generic `ScalarValue`. ([#1327])
    - Generating of `FromScalarValue` implementation. ([#1329])
    - Support for concrete and `impl Display` return types in provided `to_output()` function. ([#1330])
    - Generating of `ToScalarValue` implementation. ([#1330])

### Changed

- Upgraded [GraphiQL] to [5.2.0 version](https://github.com/graphql/graphiql/blob/graphiql%405.2.0/packages/graphiql/CHANGELOG.md#520). ([#1339])
- Lifted `Sized` requirement from `ToInputValue` conversion trait. ([#1330]) 

### Fixed

- Incorrect error propagation inside fragments. ([#1318], [#1287])

[#819]: /../../issues/819
[#1247]: /../../pull/1247
[#1252]: /../../pull/1252
[#1270]: /../../issues/1270
[#1271]: /../../pull/1271
[#1272]: /../../pull/1272
[#1275]: /../../pull/1275
[#1277]: /../../pull/1277
[#1278]: /../../pull/1278
[#1281]: /../../pull/1281
[#1284]: /../../pull/1284
[#1287]: /../../issues/1287
[#1293]: /../../pull/1293
[#1311]: /../../pull/1311
[#1318]: /../../pull/1318
[#1322]: /../../pull/1322
[#1324]: /../../pull/1324
[#1327]: /../../pull/1327
[#1329]: /../../pull/1329
[#1330]: /../../pull/1330
[#1339]: /../../pull/1339
[#1346]: /../../pull/1346
[1b1fc618]: /../../commit/1b1fc61879ffdd640d741e187dc20678bf7ab295
[20609366]: /../../commit/2060936635609b0186d46d8fbd06eb30fce660e3
[4b14c015]: /../../commit/4b14c015018d31cb6df848efdee24d96416b76d9




## [0.16.2] · 2025-06-25
[0.16.2]: /../../tree/juniper-v0.16.2/juniper

[Diff](/../../compare/juniper-v0.16.1...juniper-v0.16.2) | [Milestone](/../../milestone/8)

### Fixed

- Non-pinned versions of [GraphiQL]-related libraries in HTML page returned by `graphiql_source()`. ([ed2ef133], [#1332])

[#1332]: /../../issues/1332
[ed2ef133]: /../../commit/ed2ef13358a84bf9cc43835d4495b2b3395e7392




## [0.16.1] · 2024-04-04
[0.16.1]: /../../tree/juniper-v0.16.1/juniper

[Diff](/../../compare/juniper-v0.16.0...juniper-v0.16.1) | [Milestone](/../../milestone/6)

### Changed

- Updated [GraphiQL] to 3.1.2 version. ([#1251])

[#1251]: /../../pull/1251




## [0.16.0] · 2024-03-20
[0.16.0]: /../../tree/juniper-v0.16.0/juniper

[Diff](/../../compare/juniper-v0.15.12...juniper-v0.16.0) | [Milestone](/../../milestone/4)

### BC Breaks

- [October 2021] GraphQL spec: ([#1000])
    - Forbade [`__typename` field on `subscription` operations](https://spec.graphql.org/October2021#note-bc213). ([#1001])
    - Supported `isRepeatable` field on directives. ([#1003])
    - Supported `__Schema.description`, `__Type.specifiedByURL` and `__Directive.isRepeatable` fields in introspection. ([#1003])
    - Supported directives on variables definitions. ([#1005])
- Replaced `Visitor` associated type with `DeserializeOwned` requirement in `ScalarValue` trait. ([#985])
- `#[graphql_object]` and `#[graphql_subscription]` expansions now preserve defined `impl` blocks "as is" and reuse defined methods in opaque way. ([#971])
- Renamed `rename = "<policy>"` attribute argument to `rename_all = "<policy>"` (following `serde` style). ([#971])
- Upgraded [`bson` crate] integration to [2.0 version](https://github.com/mongodb/bson-rust/releases/tag/v2.0.0). ([#979])
- Upgraded [`uuid` crate] integration to [1.0 version](https://github.com/uuid-rs/uuid/releases/tag/1.0.0). ([#1057])
- Upgraded [`chrono-tz` crate] integration to [0.8 version](https://github.com/chronotope/chrono-tz/blob/ea628d3131b4a659acb42dbac885cfd08a2e5de9/CHANGELOG.md#080). ([#1119])
- Upgraded [`bigdecimal` crate] integration to 0.4 version. ([#1176])
- Made `FromInputValue` trait methods fallible to allow post-validation. ([#987])
- Redesigned `#[graphql_interface]` macro: ([#1009])
    - Removed support for `dyn` attribute argument (interface values as trait objects).
    - Removed support for `downcast` attribute argument (custom resolution into implementer types).
    - Removed support for `async` trait methods (not required anymore).
    - Removed necessity of writing `impl Trait for Type` blocks (interfaces are implemented just by matching their fields now). ([#113])
    - Forbade default implementations of non-ignored trait methods.
    - Supported coercion of additional `null`able arguments and return sub-typing on implementer.
    - Supported `rename_all = "<policy>"` attribute argument influencing all its fields and their arguments. ([#971])
    - Supported interfaces implementing other interfaces. ([#1028])
- Split `#[derive(GraphQLScalarValue)]` macro into: 
    - `#[derive(GraphQLScalar)]` for implementing GraphQL scalar: ([#1017]) 
        - Supported generic `ScalarValue`.
        - Supported structs with single named field.
        - Supported overriding resolvers with external functions, methods or modules.
        - Supported `specified_by_url` attribute argument. ([#1003], [#1000])
    - `#[derive(ScalarValue)]` for implementing `ScalarValue` trait: ([#1025])
        - Removed `Serialize` implementation (now should be provided explicitly). ([#985])
- Redesigned `#[graphql_scalar]` macro: ([#1014])
    - Changed `from_input_value()` return type from `Option` to `Result`. ([#987]) 
    - Mirrored new `#[derive(GraphQLScalar)]` macro.
    - Supported usage on type aliases in case `#[derive(GraphQLScalar)]` isn't applicable because of [orphan rules].
- Renamed `ScalarValue::as_boolean` method to `ScalarValue::as_bool`. ([#1025])
- Reworked [`chrono` crate] integration GraphQL scalars according to [graphql-scalars.dev] specs: ([#1010])
    - Disabled `chrono` [Cargo feature] by default.
    - Removed `scalar-naivetime` [Cargo feature].
- Removed lifetime parameter from `ParseError`, `GraphlQLError`, `GraphQLBatchRequest` and `GraphQLRequest`. ([#1081], [#528])
- Upgraded [GraphiQL] to 3.1.1 version (requires new [`graphql-transport-ws` GraphQL over WebSocket Protocol] integration on server, see `juniper_warp/examples/subscription.rs`). ([#1188], [#1193], [#1246])
- Abstracted `Spanning::start` and `Spanning::end` fields into separate struct `Span`. ([#1207], [#1208])
- Removed `graphql-parser-integration` and `graphql-parser` [Cargo feature]s by merging them into `schema-language` [Cargo feature]. ([#1237])
- Renamed `RootNode::as_schema_language()` method as `RootNode::as_sdl()`. ([#1237]) 
- Renamed `RootNode::as_parser_document()` method as `RootNode::as_document()`. ([#1237])
- Reworked look-ahead machinery: ([#1212])
    - Turned from eagerly-evaluated into lazy-evaluated:
        - Made `LookAheadValue::List` to contain new iterable `LookAheadList` type.
        - Made `LookAheadValue::Object` to contain new iterable `LookAheadObject` type.
    - Removed `LookAheadMethods` trait and redundant `ConcreteLookAheadSelection` type, making all APIs accessible as inherent methods on `LookAheadSelection` and `LookAheadChildren` decoupled types:
        - Moved `LookAheadMethods::child_names()` to `LookAheadChildren::names()`.
        - Moved `LookAheadMethods::has_children()` to `LookAheadChildren::is_empty()`.
        - Moved `LookAheadMethods::select_child()` to `LookAheadChildren::select()`.
        - Moved `LookAheadSelection::for_explicit_type()` to `LookAheadSelection::children_for_explicit_type()`.
        - Made `LookAheadSelection::arguments()` returning iterator over `LookAheadArgument`.
        - Made `LookAheadSelection::children()` returning `LookAheadChildren`.
    - Added `Span` to `Arguments` and `LookAheadArguments`. ([#1206], [#1209])
- Disabled `bson`, `url`, `uuid` and `schema-language` [Cargo feature]s by default. ([#1230])

### Added

- Usage of Rust arrays as GraphQL lists. ([#966], [#918])
- `From` implementations for `InputValue` mirroring the ones for `Value` and better support for `Option` handling. ([#996])
- `null` in addition to `None` for creating `Value::Null` in `graphql_value!` macro (following `serde_json::json!` style). ([#996])
- `graphql_input_value!` and `graphql_vars!` macros. ([#996])
- [`time` crate] integration behind `time` [Cargo feature]. ([#1006])
- `#[derive(GraphQLInterface)]` macro allowing using structs as GraphQL interfaces. ([#1026])
- [`bigdecimal` crate] integration behind `bigdecimal` [Cargo feature]. ([#1060])
- [`rust_decimal` crate] integration behind `rust_decimal` [Cargo feature]. ([#1060])
- `js` [Cargo feature] enabling `js-sys` and `wasm-bindgen` support for `wasm32-unknown-unknown` target. ([#1118], [#1147])
- `LookAheadMethods::applies_for()` method. ([#1138], [#1145])
- `LookAheadMethods::field_original_name()` and `LookAheadMethods::field_alias()` methods. ([#1199])
- [`anyhow` crate] integration behind `anyhow` and `backtrace` [Cargo feature]s. ([#1215], [#988])
- `RootNode::disable_introspection()` applying additional `validation::rules::disable_introspection`, and `RootNode::enable_introspection()` reverting it. ([#1227], [#456])
- `Clone` and `PartialEq` implementations for `GraphQLResponse`. ([#1228], [#103])

### Changed

- Made `GraphQLRequest` fields public. ([#750])
- Relaxed [object safety] requirement for `GraphQLValue` and `GraphQLValueAsync` traits. ([ba1ed85b])
- Updated [GraphQL Playground] to 1.7.28 version. ([#1190])
- Improve validation errors for input values. ([#811], [#693])

## Fixed

- Unsupported spreading GraphQL interface fragments on unions and other interfaces. ([#965], [#798])
- Unsupported expressions in `graphql_value!` macro. ([#996], [#503])
- Incorrect GraphQL list coercion rules: `null` cannot be coerced to an `[Int!]!` or `[Int]!`. ([#1004])
- All procedural macros expansion inside `macro_rules!`. ([#1054], [#1051])
- Incorrect input value coercion with defaults. ([#1080], [#1073])
- Incorrect error when explicit `null` provided for `null`able list input parameter. ([#1086], [#1085])
- Stack overflow on nested GraphQL fragments. ([CVE-2022-31173])
- Unstable definitions order in schema generated by `RootNode::as_sdl()`. ([#1237], [#1134])
- Unstable definitions order in schema generated by `introspect()` or other introspection queries. ([#1239], [#1134])

[#103]: /../../issues/103
[#113]: /../../issues/113
[#456]: /../../issues/456
[#503]: /../../issues/503
[#528]: /../../issues/528
[#693]: /../../issues/693
[#750]: /../../issues/750
[#798]: /../../issues/798
[#811]: /../../pull/811
[#918]: /../../issues/918
[#965]: /../../pull/965
[#966]: /../../pull/966
[#971]: /../../pull/971
[#979]: /../../pull/979
[#985]: /../../pull/985
[#987]: /../../pull/987
[#988]: /../../issues/988
[#996]: /../../pull/996
[#1000]: /../../issues/1000
[#1001]: /../../pull/1001
[#1003]: /../../pull/1003
[#1004]: /../../pull/1004
[#1005]: /../../pull/1005
[#1006]: /../../pull/1006
[#1009]: /../../pull/1009
[#1010]: /../../pull/1010
[#1014]: /../../pull/1014
[#1017]: /../../pull/1017
[#1025]: /../../pull/1025
[#1026]: /../../pull/1026
[#1028]: /../../pull/1028
[#1051]: /../../issues/1051
[#1054]: /../../pull/1054
[#1057]: /../../pull/1057
[#1060]: /../../pull/1060
[#1073]: /../../issues/1073
[#1080]: /../../pull/1080
[#1081]: /../../pull/1081
[#1085]: /../../issues/1085
[#1086]: /../../pull/1086
[#1118]: /../../issues/1118
[#1119]: /../../pull/1119
[#1134]: /../../issues/1134
[#1138]: /../../issues/1138
[#1145]: /../../pull/1145
[#1147]: /../../pull/1147
[#1176]: /../../pull/1176
[#1188]: /../../pull/1188
[#1190]: /../../pull/1190
[#1193]: /../../pull/1193
[#1199]: /../../pull/1199
[#1206]: /../../pull/1206
[#1207]: /../../pull/1207
[#1208]: /../../pull/1208
[#1209]: /../../pull/1209
[#1212]: /../../pull/1212
[#1215]: /../../pull/1215
[#1227]: /../../pull/1227
[#1228]: /../../pull/1228
[#1230]: /../../pull/1230
[#1237]: /../../pull/1237
[#1239]: /../../pull/1239
[#1246]: /../../pull/1246
[ba1ed85b]: /../../commit/ba1ed85b3c3dd77fbae7baf6bc4e693321a94083
[CVE-2022-31173]: /../../security/advisories/GHSA-4rx6-g5vg-5f3j




## Previous releases

See [old CHANGELOG](/../../blob/juniper-v0.15.12/juniper/CHANGELOG.md).




[`anyhow` crate]: https://docs.rs/anyhow
[`arcstr` crate]: https://docs.rs/arcstr
[`bigdecimal` crate]: https://docs.rs/bigdecimal
[`bson` crate]: https://docs.rs/bson
[`chrono` crate]: https://docs.rs/chrono
[`chrono-tz` crate]: https://docs.rs/chrono-tz
[`compact_str` crate]: https://docs.rs/compact_str
[`derive_more` crate]: https://docs.rs/derive_more
[`jiff` crate]: https://docs.rs/jiff
[`time` crate]: https://docs.rs/time
[Cargo feature]: https://doc.rust-lang.org/cargo/reference/features.html
[`graphql-transport-ws` GraphQL over WebSocket Protocol]: https://github.com/enisdenjo/graphql-ws/v5.14.0/PROTOCOL.md 
[GraphiQL]: https://github.com/graphql/graphiql
[GraphQL Playground]: https://github.com/prisma/graphql-playground
[graphql-scalars.dev]: https://graphql-scalars.dev
[MSRV]: https://doc.rust-lang.org/cargo/reference/manifest.html#the-rust-version-field
[October 2021]: https://spec.graphql.org/October2021
[object safety]: https://doc.rust-lang.org/reference/items/traits.html#object-safety
[orphan rules]: https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
[Semantic Versioning 2.0.0]: https://semver.org
[September 2025]: https://spec.graphql.org/September2025
[SDL]: https://graphql.org/learn/schema#type-language
