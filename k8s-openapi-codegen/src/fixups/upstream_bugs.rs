#![deny(unused)]

//! These fixups correspond to bugs in the upstream swagger spec.

// `StatefulSetSpec::volumeClaimTemplates` should be a map list keyed by `metadata.name`.
//
// The upstream Go source annotates `StatefulSetSpec.volumeClaimTemplates` with `// +listType=atomic`,
// which propagates to `x-kubernetes-list-type: atomic` in the OpenAPI spec. Semantically it should
// be a map list keyed by `metadata.name`, because each PVC in a StatefulSet has a unique name and
// merging by identity is the correct behavior.
//
// One possible reason this is not fixed upstream yet could be a limitation of the Kubernetes
// annotation system: `// +listMapKey=<field>` only supports direct scalar fields on the item type,
// but `PersistentVolumeClaim` carries its name via an embedded `ObjectMeta` (i.e. `metadata.name`
// in JSON), not as a top-level field. There is no existing precedent or tooling support for a
// nested `listMapKey` path in the Kubernetes codebase.
//
// We therefore fix it here by overriding the merge type after parsing the spec.
//
// Ref: https://github.com/kubernetes/kubernetes/issues/74819
pub(crate) fn appsv1_statefulsetspec_volume_claim_templates_merge_strategy(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
    let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apps.v1.StatefulSetSpec".to_owned());
    if
        let Some(definition) = spec.definitions.get_mut(&definition_path) &&
        let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
        let Some((property_schema, _required)) = properties.get_mut("volumeClaimTemplates") &&
        let crate::swagger20::MergeType::List { strategy, keys, .. } = &mut property_schema.merge_type &&
        *strategy == crate::swagger20::KubernetesListType::Atomic &&
        keys.is_empty()
    {
        *strategy = crate::swagger20::KubernetesListType::Map;
        *keys = vec!["metadata.name".to_string()];
        return Ok(());
    }

    Err("never applied apps.k8s.io/v1.StatefulSetSpec volumeClaimTemplates list merge override".into())
}

// Path operation annotated with a "x-kubernetes-group-version-kind" that references a type that doesn't exist in the schema.
//
// Ref: https://github.com/kubernetes/kubernetes/pull/66807
#[allow(clippy::if_same_then_else)]
pub(crate) fn connect_options_gvk(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
    let mut found = false;

    for operation in &mut spec.operations {
        if
            let Some(kubernetes_group_kind_version) = &mut operation.kubernetes_group_kind_version &&
            kubernetes_group_kind_version.group.is_empty() && kubernetes_group_kind_version.version == "v1"
        {
            let kind = &mut kubernetes_group_kind_version.kind;
            if &*kind == "NodeProxyOptions" {
                *kind = "Node".to_string();
                found = true;
            }
            else if &*kind == "PodAttachOptions" {
                *kind = "Pod".to_string();
                found = true;
            }
            else if &*kind == "PodExecOptions" {
                *kind = "Pod".to_string();
                found = true;
            }
            else if &*kind == "PodPortForwardOptions" {
                *kind = "Pod".to_string();
                found = true;
            }
            else if &*kind == "PodProxyOptions" {
                *kind = "Pod".to_string();
                found = true;
            }
            else if &*kind == "ServiceProxyOptions" {
                *kind = "Service".to_string();
                found = true;
            }
        }
    }

    if found {
        Ok(())
    }
    else {
        Err("never applied connect options kubernetes_group_kind_version override".into())
    }
}

pub(crate) mod optional_properties {
    // The spec says that this property is an array, but it can be null.
    //
    // Override it to be optional to achieve the same effect.
    pub(crate) fn eventsv1_event(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.events.v1.Event".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("eventTime") &&
            property.1
        {
            property.1 = false;
            return Ok(());
        }

        Err("never applied events.k8s.io/v1.Event optional properties override".into())
    }

    pub(crate) mod spec {
        pub(crate) fn apiserverinternal_storage_version(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apiserverinternal.v1alpha1.StorageVersion".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied StorageVersion optional properties override".into())
        }

        pub(crate) fn authentication_token_request(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.authentication.v1.TokenRequest".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied TokenRequest optional properties override".into())
        }

        pub(crate) fn resourcev1beta1_device_class(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta1.DeviceClass".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta1.DeviceClass optional properties override".into())
        }

        pub(crate) fn resourcev1beta1_resource_claim(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta1.ResourceClaim".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta1.ResourceClaim optional properties override".into())
        }

        pub(crate) fn resourcev1beta1_resource_claim_template(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta1.ResourceClaimTemplate".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta1.ResourceClaimTemplate optional properties override".into())
        }

        pub(crate) fn resourcev1beta1_resource_claim_template_spec(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta1.ResourceClaimTemplateSpec".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta1.ResourceClaimTemplateSpec optional properties override".into())
        }

        pub(crate) fn resourcev1beta2_device_class(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta2.DeviceClass".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta2.DeviceClass optional properties override".into())
        }

        pub(crate) fn resourcev1beta2_resource_claim(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta2.ResourceClaim".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta2.ResourceClaim optional properties override".into())
        }

        pub(crate) fn resourcev1beta2_resource_claim_template(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta2.ResourceClaimTemplate".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta2.ResourceClaimTemplate optional properties override".into())
        }

        pub(crate) fn resourcev1beta2_resource_claim_template_spec(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1beta2.ResourceClaimTemplateSpec".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1beta2.ResourceClaimTemplateSpec optional properties override".into())
        }

        pub(crate) fn resourcev1_device_class(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1.DeviceClass".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1.DeviceClass optional properties override".into())
        }

        pub(crate) fn resourcev1_resource_claim(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1.ResourceClaim".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1.ResourceClaim optional properties override".into())
        }

        pub(crate) fn resourcev1_resource_claim_template(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1.ResourceClaimTemplate".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1.ResourceClaimTemplate optional properties override".into())
        }

        pub(crate) fn resourcev1_resource_claim_template_spec(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.resource.v1.ResourceClaimTemplateSpec".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied v1.ResourceClaimTemplateSpec optional properties override".into())
        }

        pub(crate) fn storage_csi_driver(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.storage.v1.CSIDriver".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied CSIDriver optional properties override".into())
        }

        pub(crate) fn storage_csi_node(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.storage.v1.CSINode".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                property.1
            {
                property.1 = false;
                return Ok(());
            }

            Err("never applied CSINode optional properties override".into())
        }

    }
}

// The spec says that this property is optional, but it's required.
//
// Override it to be required.
pub(crate) mod required_properties {
    // `ConfigMapEnvSource::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn config_map_env_source(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.ConfigMapEnvSource".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied ConfigMapEnvSource required properties override".into())
    }

    // `ConfigMapKeySelector::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn config_map_key_selector(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.ConfigMapKeySelector".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied ConfigMapKeySelector required properties override".into())
    }

    // `ConfigMapProjection::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn config_map_projection(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.ConfigMapProjection".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied ConfigMapProjection required properties override".into())
    }

    // `ConfigMapVolumeSource::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn config_map_volume_source(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.ConfigMapVolumeSource".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied ConfigMapVolumeSource required properties override".into())
    }

    // `LocalObjectReference::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn local_object_reference(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.LocalObjectReference".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied LocalObjectReference required properties override".into())
    }

    // `SecretEnvSource::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn secret_env_source(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.SecretEnvSource".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied SecretEnvSource required properties override".into())
    }

    // `SecretKeySelector::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn secret_key_selector(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.SecretKeySelector".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied SecretKeySelector required properties override".into())
    }

    // `SecretProjection::name`
    //
    // Ref: https://github.com/kubernetes/kubernetes/pull/124694
    pub(crate) fn secret_projection(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
        let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.core.v1.SecretProjection".to_owned());
        if
            let Some(definition) = spec.definitions.get_mut(&definition_path) &&
            let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
            let Some(property) = properties.get_mut("name") &&
            !property.1
        {
            property.1 = true;
            return Ok(());
        }

        Err("never applied SecretProjection required properties override".into())
    }

    pub(crate) mod spec {
        pub(crate) fn admissionregistration_validating_admission_policy_binding(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.admissionregistration.v1.ValidatingAdmissionPolicyBinding".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied ValidatingAdmissionPolicyBinding required properties override".into())
        }

        pub(crate) fn apps_daemon_set(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apps.v1.DaemonSet".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied DaemonSet required properties override".into())
        }

        pub(crate) fn apps_deployment(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apps.v1.Deployment".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied Deployment required properties override".into())
        }

        pub(crate) fn apps_replica_set(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apps.v1.ReplicaSet".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied ReplicaSet required properties override".into())
        }

        pub(crate) fn apps_stateful_set(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.apps.v1.StatefulSet".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied StatefulSet required properties override".into())
        }

        pub(crate) fn autoscalingv1_horizontal_pod_autoscaler(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.autoscaling.v1.HorizontalPodAutoscaler".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1.HorizontalPodAutoscaler required properties override".into())
        }

        pub(crate) fn autoscalingv2_horizontal_pod_autoscaler(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.autoscaling.v2.HorizontalPodAutoscaler".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v2.HorizontalPodAutoscaler required properties override".into())
        }

        pub(crate) fn batch_cron_job(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.batch.v1.CronJob".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied CronJob required properties override".into())
        }

        pub(crate) fn batch_job(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.batch.v1.Job".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied Job required properties override".into())
        }

        pub(crate) fn batch_job_template_spec(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.batch.v1.JobTemplateSpec".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied JobTemplateSpec required properties override".into())
        }

        pub(crate) fn coordinationv1alpha2_lease_candidate(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.coordination.v1alpha2.LeaseCandidate".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1alpha2.LeaseCandidate required properties override".into())
        }

        pub(crate) fn coordinationv1beta1_lease_candidate(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.coordination.v1beta1.LeaseCandidate".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1beta1.LeaseCandidate required properties override".into())
        }

        pub(crate) fn flowcontrol_flow_schema(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.flowcontrol.v1.FlowSchema".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied FlowSchema required properties override".into())
        }

        pub(crate) fn flowcontrol_priority_level_configuration(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.flowcontrol.v1.PriorityLevelConfiguration".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied PriorityLevelConfiguration required properties override".into())
        }

        pub(crate) fn networkingv1beta1_ip_address(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.networking.v1beta1.IPAddress".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1beta1.IPAddress required properties override".into())
        }

        pub(crate) fn networkingv1_ip_address(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.networking.v1.IPAddress".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1.IPAddress required properties override".into())
        }

        pub(crate) fn networkingv1_ingress_class(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.networking.v1.IngressClass".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied IngressClass required properties override".into())
        }

        pub(crate) fn storagemigrationv1alpha1_storage_version_migration(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.storagemigration.v1alpha1.StorageVersionMigration".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1alpha1.StorageVersionMigration required properties override".into())
        }

        pub(crate) fn storagemigrationv1beta1_storage_version_migration(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.storagemigration.v1beta1.StorageVersionMigration".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1beta1.StorageVersionMigration required properties override".into())
        }

        pub(crate) fn storagemigrationv1_storage_version_migration(spec: &mut crate::swagger20::Spec) -> Result<(), crate::Error> {
            let definition_path = crate::swagger20::DefinitionPath("io.k8s.api.storagemigration.v1.StorageVersionMigration".to_owned());
            if
                let Some(definition) = spec.definitions.get_mut(&definition_path) &&
                let crate::swagger20::SchemaKind::Properties(properties) = &mut definition.kind &&
                let Some(property) = properties.get_mut("spec") &&
                !property.1
            {
                property.1 = true;
                return Ok(());
            }

            Err("never applied v1.StorageVersionMigration required properties override".into())
        }
    }
}
