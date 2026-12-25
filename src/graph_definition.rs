use http::Method;
use serde_derive::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{Display, EnumString};
use typed_builder::TypedBuilder;

use crate::client::*;
use crate::error::Result;
use crate::service::ServiceName;

/// A graph definition
#[derive(PartialEq, Clone, Debug, TypedBuilder, Serialize, Deserialize)]
#[builder(field_defaults(setter(into)))]
#[serde(rename_all = "camelCase")]
pub struct GraphDefinition {
    pub name: String,
    #[builder(default)]
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub display_name: String,
    #[builder(default)]
    #[serde(default)]
    pub unit: GraphUnit,
    #[builder(default)]
    #[serde(default)]
    pub metrics: Vec<GraphMetric>,
    /// Whether the metrics are deleted automatically, which is treated as `true` if omitted.
    /// It can be set to `false` only if a metric name contains a wildcard.
    #[builder(default, setter(!into, strip_option))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_auto_delete_enabled: Option<bool>,
}

/// A graph metric
#[derive(PartialEq, Clone, Debug, TypedBuilder, Serialize, Deserialize)]
#[builder(field_defaults(setter(into)))]
#[serde(rename_all = "camelCase")]
pub struct GraphMetric {
    pub name: String,
    #[builder(default, setter(strip_option))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[builder(default)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_stacked: bool,
}

/// A graph metric unit
#[derive(
    PartialEq, Clone, Debug, Default, Display, EnumString, SerializeDisplay, DeserializeFromStr,
)]
#[strum(serialize_all = "lowercase")]
pub enum GraphUnit {
    #[default]
    Float,
    Integer,
    Percentage,
    Seconds,
    Milliseconds,
    Bytes,
    #[strum(serialize = "bytes/sec")]
    BytesPerSec,
    #[strum(serialize = "bits/sec")]
    BitsPerSec,
    IOPS,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::json;

    fn graph_definition_example1() -> GraphDefinition {
        GraphDefinition::builder().name("custom.metric").build()
    }

    fn json_example1() -> serde_json::Value {
        json!({
            "name": "custom.metric",
            "unit": "float",
            "metrics": [],
        })
    }

    fn graph_definition_example2() -> GraphDefinition {
        GraphDefinition::builder()
            .name("custom.metric")
            .display_name("This is a graph display name.")
            .unit(GraphUnit::Percentage)
            .metrics([
                GraphMetric::builder().name("custom.metric.foo").build(),
                GraphMetric::builder()
                    .name("custom.metric.bar")
                    .display_name("Metric bar")
                    .is_stacked(false)
                    .build(),
                GraphMetric::builder()
                    .name("custom.metric.baz")
                    .is_stacked(true)
                    .build(),
            ])
            .build()
    }

    fn json_example2() -> serde_json::Value {
        json!({
            "name": "custom.metric",
            "displayName": "This is a graph display name.",
            "unit": "percentage",
            "metrics": [
                { "name": "custom.metric.foo" },
                { "name": "custom.metric.bar", "displayName": "Metric bar" },
                { "name": "custom.metric.baz", "isStacked": true },
            ],
        })
    }

    fn graph_definition_example3() -> GraphDefinition {
        GraphDefinition::builder()
            .name("custom.metric.#")
            .unit(GraphUnit::Integer)
            .metrics([GraphMetric::builder().name("custom.metric.#.*").build()])
            .is_auto_delete_enabled(false)
            .build()
    }

    fn json_example3() -> serde_json::Value {
        json!({
            "name": "custom.metric.#",
            "unit": "integer",
            "metrics": [
                { "name": "custom.metric.#.*" },
            ],
            "isAutoDeleteEnabled": false,
        })
    }

    #[rstest]
    #[case(graph_definition_example1(), json_example1())]
    #[case(graph_definition_example2(), json_example2())]
    #[case(graph_definition_example3(), json_example3())]
    fn test_graph_definition(
        #[case] graph_definition: GraphDefinition,
        #[case] json: serde_json::Value,
    ) {
        assert_eq!(serde_json::to_value(&graph_definition).unwrap(), json);
        assert_eq!(graph_definition, serde_json::from_value(json).unwrap());
    }

    #[rstest]
    #[case(GraphUnit::Float, "float")]
    #[case(GraphUnit::Integer, "integer")]
    #[case(GraphUnit::Percentage, "percentage")]
    #[case(GraphUnit::Seconds, "seconds")]
    #[case(GraphUnit::Milliseconds, "milliseconds")]
    #[case(GraphUnit::Bytes, "bytes")]
    #[case(GraphUnit::BytesPerSec, "bytes/sec")]
    #[case(GraphUnit::BitsPerSec, "bits/sec")]
    #[case(GraphUnit::IOPS, "iops")]
    fn test_graph_unit(#[case] graph_unit: GraphUnit, #[case] graph_unit_str: &str) {
        assert_eq!(graph_unit.to_string(), graph_unit_str);
        assert_eq!(graph_unit, graph_unit_str.parse().unwrap());
        assert_eq!(
            graph_unit,
            serde_json::from_value(graph_unit_str.into()).unwrap()
        );
        assert_eq!(serde_json::to_value(graph_unit).unwrap(), graph_unit_str);
    }
}

impl Client {
    /// Creates new graph definitions.
    ///
    /// See <https://mackerel.io/api-docs/entry/host-metrics#post-graphdef>.
    pub async fn create_graph_definitions(
        &self,
        graph_definitions: impl IntoIterator<Item = GraphDefinition>,
    ) -> Result<()> {
        self.request(
            Method::POST,
            "/api/v0/graph-defs/create",
            query_params![],
            request_body!(graph_definitions.into_iter().collect::<Vec<_>>()),
            response_body!(),
        )
        .await
    }

    /// Deletes a graph definition.
    ///
    /// See <https://mackerel.io/api-docs/entry/host-metrics#delete-graphdef>.
    pub async fn delete_graph_definition(&self, name: impl AsRef<str>) -> Result<()> {
        self.request(
            Method::DELETE,
            "/api/v0/graph-defs",
            query_params![],
            request_body! { name: String = name.as_ref().to_owned() },
            response_body!(),
        )
        .await
    }

    /// Deletes a service graph definition.
    ///
    /// See <https://mackerel.io/api-docs/entry/service-metrics#delete-graph-def>.
    pub async fn delete_service_graph_definition(
        &self,
        service_name: impl Into<ServiceName>,
        name: impl AsRef<str>,
    ) -> Result<()> {
        self.request(
            Method::DELETE,
            format!(
                "/api/v0/services/{}/graph-defs/{}",
                service_name.into(),
                name.as_ref()
            ),
            query_params![],
            request_body![],
            response_body!(),
        )
        .await
    }
}

#[cfg(test)]
mod client_tests {
    use crate::graph_definition::*;
    use crate::tests::*;

    #[tokio::test]
    async fn create_graph_definitions() {
        let server = test_server! {
            method = POST,
            path = "/api/v0/graph-defs/create",
            request = json!([
                {
                    "name": "custom.metric",
                    "displayName": "This is a graph display name.",
                    "unit": "percentage",
                    "metrics": [
                        { "name": "custom.metric.foo" },
                        { "name": "custom.metric.bar", "displayName": "Metric bar" },
                        { "name": "custom.metric.baz", "isStacked": true },
                    ],
                },
            ]),
            response = json!({ "success": true }),
        };
        assert_eq!(
            test_client!(server)
                .create_graph_definitions([GraphDefinition::builder()
                    .name("custom.metric")
                    .display_name("This is a graph display name.")
                    .unit(GraphUnit::Percentage)
                    .metrics([
                        GraphMetric::builder().name("custom.metric.foo").build(),
                        GraphMetric::builder()
                            .name("custom.metric.bar")
                            .display_name("Metric bar")
                            .is_stacked(false)
                            .build(),
                        GraphMetric::builder()
                            .name("custom.metric.baz")
                            .is_stacked(true)
                            .build(),
                    ])
                    .build()])
                .await,
            Ok(()),
        );
    }

    #[tokio::test]
    async fn delete_graph_definition() {
        let server = test_server! {
            method = DELETE,
            path = "/api/v0/graph-defs",
            request = json!({ "name": "custom.metric" }),
            response = json!({ "success": true }),
        };
        assert_eq!(
            test_client!(server)
                .delete_graph_definition("custom.metric")
                .await,
            Ok(()),
        );
        assert_eq!(
            test_client!(server)
                .delete_graph_definition(String::from("custom.metric"))
                .await,
            Ok(()),
        );
    }

    #[tokio::test]
    async fn delete_service_graph_definition() {
        let server = test_server! {
            method = DELETE,
            path = "/api/v0/services/service0/graph-defs/custom.metric",
            response = json!({ "success": true }),
        };
        assert_eq!(
            test_client!(server)
                .delete_service_graph_definition("service0", "custom.metric")
                .await,
            Ok(()),
        );
        assert_eq!(
            test_client!(server)
                .delete_service_graph_definition(
                    ServiceName::from("service0"),
                    String::from("custom.metric")
                )
                .await,
            Ok(()),
        );
    }
}
