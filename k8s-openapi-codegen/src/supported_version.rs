pub(crate) const ALL: &[SupportedVersion] = &[
    SupportedVersion::V1_34,
    SupportedVersion::V1_35,
    SupportedVersion::V1_36,
    SupportedVersion::V1_37,
    SupportedVersion::V1_38,
];

#[derive(Clone, Copy, Debug)]
pub(crate) enum SupportedVersion {
    V1_34,
    V1_35,
    V1_36,
    V1_37,
    V1_38,
}

impl SupportedVersion {
    pub(crate) fn name(self) -> &'static str {
        match self {
            SupportedVersion::V1_34 => "1.34",
            SupportedVersion::V1_35 => "1.35",
            SupportedVersion::V1_36 => "1.36",
            SupportedVersion::V1_37 => "1.37",
            SupportedVersion::V1_38 => "1.38",
        }
    }

    pub(crate) fn mod_root(self) -> &'static str {
        match self {
            SupportedVersion::V1_34 => "v1_34",
            SupportedVersion::V1_35 => "v1_35",
            SupportedVersion::V1_36 => "v1_36",
            SupportedVersion::V1_37 => "v1_37",
            SupportedVersion::V1_38 => "v1_38",
        }
    }

    pub(crate) fn spec_url(self) -> &'static str {
        match self {
            SupportedVersion::V1_34 => "https://raw.githubusercontent.com/kubernetes/kubernetes/v1.34.13/api/openapi-spec/swagger.json",
            SupportedVersion::V1_35 => "https://raw.githubusercontent.com/kubernetes/kubernetes/v1.35.12/api/openapi-spec/swagger.json",
            SupportedVersion::V1_36 => "https://raw.githubusercontent.com/kubernetes/kubernetes/v1.36.8/api/openapi-spec/swagger.json",
            SupportedVersion::V1_37 => "https://raw.githubusercontent.com/kubernetes/kubernetes/v1.37.4/api/openapi-spec/swagger.json",
            SupportedVersion::V1_38 => "https://raw.githubusercontent.com/kubernetes/kubernetes/v1.38.0/api/openapi-spec/swagger.json",
        }
    }

    pub(crate) fn fixup(self, spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        #[allow(clippy::match_same_arms, clippy::type_complexity)]
        let upstream_bugs_fixups: &[fn(&mut crate::swagger20::Spec) -> Result<(), crate::Error>] = match self {
            SupportedVersion::V1_34 => &[
                crate::fixups::upstream_bugs::appsv1_statefulsetspec_volume_claim_templates_merge_strategy,
                crate::fixups::upstream_bugs::connect_options_gvk,
                crate::fixups::upstream_bugs::optional_properties::eventsv1_event,
                crate::fixups::upstream_bugs::optional_properties::spec::apiserverinternal_storage_version,
                crate::fixups::upstream_bugs::optional_properties::spec::authentication_token_request,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_driver,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_node,
                crate::fixups::upstream_bugs::required_properties::config_map_env_source,
                crate::fixups::upstream_bugs::required_properties::config_map_key_selector,
                crate::fixups::upstream_bugs::required_properties::config_map_projection,
                crate::fixups::upstream_bugs::required_properties::config_map_volume_source,
                crate::fixups::upstream_bugs::required_properties::local_object_reference,
                crate::fixups::upstream_bugs::required_properties::secret_env_source,
                crate::fixups::upstream_bugs::required_properties::secret_key_selector,
                crate::fixups::upstream_bugs::required_properties::secret_projection,
                crate::fixups::upstream_bugs::required_properties::spec::admissionregistration_validating_admission_policy_binding,
                crate::fixups::upstream_bugs::required_properties::spec::apps_daemon_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_deployment,
                crate::fixups::upstream_bugs::required_properties::spec::apps_replica_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_stateful_set,
                crate::fixups::upstream_bugs::required_properties::spec::autoscalingv1_horizontal_pod_autoscaler,
                crate::fixups::upstream_bugs::required_properties::spec::autoscalingv2_horizontal_pod_autoscaler,
                crate::fixups::upstream_bugs::required_properties::spec::batch_cron_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job_template_spec,
                crate::fixups::upstream_bugs::required_properties::spec::coordinationv1alpha2_lease_candidate,
                crate::fixups::upstream_bugs::required_properties::spec::coordinationv1beta1_lease_candidate,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_flow_schema,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_priority_level_configuration,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1beta1_ip_address,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ip_address,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ingress_class,
                crate::fixups::upstream_bugs::required_properties::spec::storagemigrationv1alpha1_storage_version_migration,
            ],

            SupportedVersion::V1_35 => &[
                crate::fixups::upstream_bugs::appsv1_statefulsetspec_volume_claim_templates_merge_strategy,
                crate::fixups::upstream_bugs::connect_options_gvk,
                crate::fixups::upstream_bugs::optional_properties::eventsv1_event,
                crate::fixups::upstream_bugs::optional_properties::spec::apiserverinternal_storage_version,
                crate::fixups::upstream_bugs::optional_properties::spec::authentication_token_request,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_driver,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_node,
                crate::fixups::upstream_bugs::required_properties::config_map_env_source,
                crate::fixups::upstream_bugs::required_properties::config_map_key_selector,
                crate::fixups::upstream_bugs::required_properties::config_map_projection,
                crate::fixups::upstream_bugs::required_properties::config_map_volume_source,
                crate::fixups::upstream_bugs::required_properties::local_object_reference,
                crate::fixups::upstream_bugs::required_properties::secret_env_source,
                crate::fixups::upstream_bugs::required_properties::secret_key_selector,
                crate::fixups::upstream_bugs::required_properties::secret_projection,
                crate::fixups::upstream_bugs::required_properties::spec::admissionregistration_validating_admission_policy_binding,
                crate::fixups::upstream_bugs::required_properties::spec::apps_daemon_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_deployment,
                crate::fixups::upstream_bugs::required_properties::spec::apps_replica_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_stateful_set,
                crate::fixups::upstream_bugs::required_properties::spec::autoscalingv1_horizontal_pod_autoscaler,
                crate::fixups::upstream_bugs::required_properties::spec::autoscalingv2_horizontal_pod_autoscaler,
                crate::fixups::upstream_bugs::required_properties::spec::batch_cron_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job_template_spec,
                crate::fixups::upstream_bugs::required_properties::spec::coordinationv1alpha2_lease_candidate,
                crate::fixups::upstream_bugs::required_properties::spec::coordinationv1beta1_lease_candidate,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_flow_schema,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_priority_level_configuration,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1beta1_ip_address,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ip_address,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ingress_class,
                crate::fixups::upstream_bugs::required_properties::spec::storagemigrationv1beta1_storage_version_migration,
            ],

            SupportedVersion::V1_36 => &[
                crate::fixups::upstream_bugs::appsv1_statefulsetspec_volume_claim_templates_merge_strategy,
                crate::fixups::upstream_bugs::connect_options_gvk,
                crate::fixups::upstream_bugs::optional_properties::eventsv1_event,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1beta2_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_device_class,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template,
                crate::fixups::upstream_bugs::optional_properties::spec::resourcev1_resource_claim_template_spec,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_driver,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_node,
                crate::fixups::upstream_bugs::required_properties::config_map_env_source,
                crate::fixups::upstream_bugs::required_properties::config_map_key_selector,
                crate::fixups::upstream_bugs::required_properties::config_map_projection,
                crate::fixups::upstream_bugs::required_properties::config_map_volume_source,
                crate::fixups::upstream_bugs::required_properties::local_object_reference,
                crate::fixups::upstream_bugs::required_properties::secret_env_source,
                crate::fixups::upstream_bugs::required_properties::secret_key_selector,
                crate::fixups::upstream_bugs::required_properties::secret_projection,
                crate::fixups::upstream_bugs::required_properties::spec::apps_daemon_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_deployment,
                crate::fixups::upstream_bugs::required_properties::spec::apps_replica_set,
                crate::fixups::upstream_bugs::required_properties::spec::apps_stateful_set,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job_template_spec,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_flow_schema,
                crate::fixups::upstream_bugs::required_properties::spec::flowcontrol_priority_level_configuration,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ingress_class,
                crate::fixups::upstream_bugs::required_properties::spec::storagemigrationv1beta1_storage_version_migration,
            ],

            SupportedVersion::V1_37 => &[
                crate::fixups::upstream_bugs::appsv1_statefulsetspec_volume_claim_templates_merge_strategy,
                crate::fixups::upstream_bugs::connect_options_gvk,
                crate::fixups::upstream_bugs::optional_properties::eventsv1_event,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_driver,
                crate::fixups::upstream_bugs::optional_properties::spec::storage_csi_node,
                crate::fixups::upstream_bugs::required_properties::config_map_env_source,
                crate::fixups::upstream_bugs::required_properties::config_map_key_selector,
                crate::fixups::upstream_bugs::required_properties::config_map_projection,
                crate::fixups::upstream_bugs::required_properties::config_map_volume_source,
                crate::fixups::upstream_bugs::required_properties::local_object_reference,
                crate::fixups::upstream_bugs::required_properties::secret_env_source,
                crate::fixups::upstream_bugs::required_properties::secret_key_selector,
                crate::fixups::upstream_bugs::required_properties::secret_projection,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job,
                crate::fixups::upstream_bugs::required_properties::spec::batch_job_template_spec,
                crate::fixups::upstream_bugs::required_properties::spec::networkingv1_ingress_class,
                crate::fixups::upstream_bugs::required_properties::spec::storagemigrationv1beta1_storage_version_migration,
                crate::fixups::upstream_bugs::required_properties::spec::storagemigrationv1_storage_version_migration,
            ],

            SupportedVersion::V1_38 => &[
                crate::fixups::upstream_bugs::appsv1_statefulsetspec_volume_claim_templates_merge_strategy,
                crate::fixups::upstream_bugs::connect_options_gvk,
                crate::fixups::upstream_bugs::optional_properties::eventsv1_event,
                crate::fixups::upstream_bugs::required_properties::config_map_env_source,
                crate::fixups::upstream_bugs::required_properties::config_map_key_selector,
                crate::fixups::upstream_bugs::required_properties::config_map_projection,
                crate::fixups::upstream_bugs::required_properties::config_map_volume_source,
                crate::fixups::upstream_bugs::required_properties::local_object_reference,
                crate::fixups::upstream_bugs::required_properties::secret_env_source,
                crate::fixups::upstream_bugs::required_properties::secret_key_selector,
                crate::fixups::upstream_bugs::required_properties::secret_projection,
            ],
        };

        let special_fixups = &[
            crate::fixups::special::json_ty::json_schema_props_or_array,
            crate::fixups::special::json_ty::json_schema_props_or_bool,
            crate::fixups::special::json_ty::json_schema_props_or_string_array,
            crate::fixups::special::quantity,
            crate::fixups::special::patch,
            crate::fixups::special::watch_event,
            crate::fixups::special::list,
            crate::fixups::special::resource_metadata_not_optional,
        ];

        for fixup in upstream_bugs_fixups.iter().chain(special_fixups) {
            fixup(spec)?;
        }

        Ok(())
    }
}
