package com.example.swaggertranslation.swagger;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.springframework.stereotype.Component;

@Component
public class Swagger2ToOpenApi3Converter {

    private static final Set<String> HTTP_METHODS = Set.of("get", "put", "post", "delete", "options", "head", "patch", "trace");

    public Map<String, Object> convert(Map<String, Object> swagger2, String fallbackTitle) {
        if (swagger2.containsKey("openapi")) {
            return deepCopyMap(swagger2);
        }
        Map<String, Object> openapi = new LinkedHashMap<>();
        openapi.put("openapi", "3.0.3");
        openapi.put("info", normalizeInfo(mapValue(swagger2.get("info")), fallbackTitle));
        openapi.put("servers", normalizeServers(swagger2));
        openapi.put("paths", normalizePaths(mapValue(swagger2.get("paths")), swagger2));

        Map<String, Object> components = normalizeComponents(swagger2);
        if (!components.isEmpty()) {
            openapi.put("components", components);
        }
        copyIfPresent(swagger2, openapi, "tags");
        copyIfPresent(swagger2, openapi, "externalDocs");
        return openapi;
    }

    private Map<String, Object> normalizeInfo(Map<String, Object> info, String fallbackTitle) {
        Map<String, Object> result = new LinkedHashMap<>();
        if (info != null) {
            result.putAll(info);
        }
        result.putIfAbsent("title", fallbackTitle == null || fallbackTitle.isBlank() ? "Converted API" : fallbackTitle);
        result.putIfAbsent("version", "1.0.0");
        return result;
    }

    private List<Map<String, Object>> normalizeServers(Map<String, Object> swagger2) {
        String scheme = firstString(listValue(swagger2.get("schemes")), "https");
        String host = stringValue(swagger2.get("host"));
        String basePath = stringValue(swagger2.get("basePath"));
        StringBuilder url = new StringBuilder();
        if (host == null || host.isBlank()) {
            url.append(basePath == null || basePath.isBlank() ? "/" : basePath);
        } else {
            url.append(scheme).append("://").append(host);
            if (basePath != null && !basePath.isBlank()) {
                url.append(basePath.startsWith("/") ? basePath : "/" + basePath);
            }
        }
        return List.of(Map.of("url", url.toString()));
    }

    private Map<String, Object> normalizePaths(Map<String, Object> swaggerPaths, Map<String, Object> swagger2) {
        Map<String, Object> result = new LinkedHashMap<>();
        if (swaggerPaths == null) {
            return result;
        }
        for (Map.Entry<String, Object> pathEntry : swaggerPaths.entrySet()) {
            Map<String, Object> pathItem = mapValue(pathEntry.getValue());
            if (pathItem == null) {
                result.put(pathEntry.getKey(), pathEntry.getValue());
                continue;
            }
            Map<String, Object> convertedPath = new LinkedHashMap<>();
            List<Map<String, Object>> commonParameters = convertParameters(listValue(pathItem.get("parameters")), swagger2);

            for (Map.Entry<String, Object> operationEntry : pathItem.entrySet()) {
                String method = operationEntry.getKey();
                if ("parameters".equals(method)) {
                    continue;
                }
                if (!HTTP_METHODS.contains(method)) {
                    convertedPath.put(method, deepCopyValue(operationEntry.getValue()));
                    continue;
                }
                Map<String, Object> operation = mapValue(operationEntry.getValue());
                if (operation == null) {
                    convertedPath.put(method, operationEntry.getValue());
                    continue;
                }
                Map<String, Object> convertedOperation = convertOperation(operation, swagger2);
                if (!commonParameters.isEmpty()) {
                    List<Map<String, Object>> operationParameters = new ArrayList<>(commonParameters);
                    operationParameters.addAll(listOfMaps(convertedOperation.get("parameters")));
                    convertedOperation.put("parameters", operationParameters);
                }
                convertedPath.put(method, convertedOperation);
            }
            result.put(pathEntry.getKey(), convertedPath);
        }
        return result;
    }

    private Map<String, Object> convertOperation(Map<String, Object> operation, Map<String, Object> swagger2) {
        Map<String, Object> result = new LinkedHashMap<>();
        for (Map.Entry<String, Object> entry : operation.entrySet()) {
            String key = entry.getKey();
            if (!"parameters".equals(key) && !"responses".equals(key) && !"consumes".equals(key) && !"produces".equals(key)) {
                result.put(key, entry.getValue());
            }
        }

        List<Map<String, Object>> parameters = convertParameters(listValue(operation.get("parameters")), swagger2);
        List<Map<String, Object>> nonBodyParameters = new ArrayList<>();
        List<Map<String, Object>> formParameters = new ArrayList<>();
        for (Map<String, Object> parameter : parameters) {
            if ("body".equals(parameter.get("in"))) {
                result.put("requestBody", bodyParameterToRequestBody(parameter, operation, swagger2));
            } else if ("formData".equals(parameter.get("in"))) {
                formParameters.add(parameter);
            } else {
                nonBodyParameters.add(parameter);
            }
        }
        if (!formParameters.isEmpty()) {
            result.put("requestBody", formParametersToRequestBody(formParameters, operation, swagger2));
        }
        if (!nonBodyParameters.isEmpty()) {
            result.put("parameters", nonBodyParameters);
        }
        result.put("responses", convertResponses(mapValue(operation.get("responses")), operation, swagger2));
        return result;
    }

    private List<Map<String, Object>> convertParameters(List<Object> parameters, Map<String, Object> swagger2) {
        List<Map<String, Object>> result = new ArrayList<>();
        if (parameters == null) {
            return result;
        }
        for (Object parameterObject : parameters) {
            Map<String, Object> parameter = mapValue(parameterObject);
            if (parameter == null) {
                continue;
            }
            parameter = resolveParameter(parameter, swagger2);
            Map<String, Object> converted = new LinkedHashMap<>();
            converted.putAll(parameter);
            Object schema = converted.remove("schema");
            Object ref = converted.remove("$ref");
            if (ref instanceof String refValue) {
                converted.put("$ref", convertComponentRef(refValue));
                result.add(converted);
                continue;
            }
            String in = stringValue(converted.get("in"));
            if ("body".equals(in)) {
                converted.put("schema", convertSchema(schema, swagger2));
            } else {
                Map<String, Object> parameterSchema = schema == null
                    ? primitiveParameterSchema(converted)
                    : convertSchema(schema, swagger2);
                applyCollectionFormat(converted);
                removeSchemaKeywordsFromParameter(converted);
                converted.put("schema", parameterSchema);
            }
            result.add(converted);
        }
        return result;
    }

    private Map<String, Object> primitiveParameterSchema(Map<String, Object> parameter) {
        Map<String, Object> schema = new LinkedHashMap<>();
        moveIfPresent(parameter, schema, "type");
        moveIfPresent(parameter, schema, "format");
        moveIfPresent(parameter, schema, "items");
        moveIfPresent(parameter, schema, "enum");
        moveIfPresent(parameter, schema, "default");
        if ("file".equals(schema.get("type"))) {
            schema.put("type", "string");
            schema.put("format", "binary");
        }
        return schema;
    }

    private void removeSchemaKeywordsFromParameter(Map<String, Object> parameter) {
        parameter.remove("type");
        parameter.remove("format");
        parameter.remove("items");
        parameter.remove("collectionFormat");
        parameter.remove("enum");
        parameter.remove("default");
    }

    private void applyCollectionFormat(Map<String, Object> parameter) {
        String collectionFormat = stringValue(parameter.get("collectionFormat"));
        if (collectionFormat == null || collectionFormat.isBlank()) {
            return;
        }
        String in = stringValue(parameter.get("in"));
        if ("multi".equals(collectionFormat)) {
            parameter.put("style", "query".equals(in) || "formData".equals(in) ? "form" : "simple");
            parameter.put("explode", true);
            return;
        }
        if ("pipes".equals(collectionFormat)) {
            parameter.put("style", "pipeDelimited");
            parameter.put("explode", false);
            return;
        }
        if ("ssv".equals(collectionFormat)) {
            parameter.put("style", "spaceDelimited");
            parameter.put("explode", false);
            return;
        }
        parameter.put("style", "simple");
        parameter.put("explode", false);
    }

    private Map<String, Object> bodyParameterToRequestBody(
        Map<String, Object> parameter,
        Map<String, Object> operation,
        Map<String, Object> swagger2
    ) {
        Map<String, Object> requestBody = new LinkedHashMap<>();
        copyIfPresent(parameter, requestBody, "description");
        Object required = parameter.get("required");
        if (required != null) {
            requestBody.put("required", required);
        }
        requestBody.put("content", contentForSchema(parameter.get("schema"), effectiveMediaTypes(operation, swagger2, "consumes")));
        return requestBody;
    }

    private Map<String, Object> formParametersToRequestBody(
        List<Map<String, Object>> parameters,
        Map<String, Object> operation,
        Map<String, Object> swagger2
    ) {
        Map<String, Object> schema = new LinkedHashMap<>();
        Map<String, Object> properties = new LinkedHashMap<>();
        List<String> required = new ArrayList<>();
        boolean hasFile = false;
        for (Map<String, Object> parameter : parameters) {
            String name = stringValue(parameter.get("name"));
            if (name == null || name.isBlank()) {
                continue;
            }
            Map<String, Object> propertySchema = mapValue(parameter.get("schema"));
            if (propertySchema == null) {
                propertySchema = new LinkedHashMap<>();
            } else {
                propertySchema = new LinkedHashMap<>(propertySchema);
            }
            if ("string".equals(propertySchema.get("type")) && "binary".equals(propertySchema.get("format"))) {
                hasFile = true;
            }
            copyIfPresent(parameter, propertySchema, "description");
            properties.put(name, propertySchema);
            if (Boolean.TRUE.equals(parameter.get("required"))) {
                required.add(name);
            }
        }
        schema.put("type", "object");
        schema.put("properties", properties);
        if (!required.isEmpty()) {
            schema.put("required", required);
        }

        Map<String, Object> requestBody = new LinkedHashMap<>();
        requestBody.put("content", contentForSchema(schema, effectiveFormMediaTypes(operation, swagger2, hasFile)));
        if (!required.isEmpty()) {
            requestBody.put("required", true);
        }
        return requestBody;
    }

    private Map<String, Object> convertResponses(
        Map<String, Object> responses,
        Map<String, Object> operation,
        Map<String, Object> swagger2
    ) {
        Map<String, Object> result = new LinkedHashMap<>();
        if (responses == null) {
            return result;
        }
        for (Map.Entry<String, Object> responseEntry : responses.entrySet()) {
            result.put(responseEntry.getKey(), convertResponse(responseEntry.getValue(), operation, swagger2));
        }
        return result;
    }

    private Object convertResponse(Object responseObject, Map<String, Object> operation, Map<String, Object> swagger2) {
        Map<String, Object> response = mapValue(responseObject);
        if (response == null) {
            return responseObject;
        }
        Object ref = response.get("$ref");
        if (ref instanceof String refValue) {
            return Map.of("$ref", convertComponentRef(refValue));
        }
        Map<String, Object> converted = new LinkedHashMap<>();
        copyIfPresent(response, converted, "description");
        Map<String, Object> headers = convertHeaders(mapValue(response.get("headers")), swagger2);
        if (!headers.isEmpty()) {
            converted.put("headers", headers);
        }
        if (response.containsKey("schema")) {
            Map<String, Object> content = contentForSchema(
                convertSchema(response.get("schema"), swagger2),
                effectiveMediaTypes(operation, swagger2, "produces")
            );
            applyResponseExamples(content, mapValue(response.get("examples")));
            converted.put("content", content);
        }
        converted.putIfAbsent("description", "");
        return converted;
    }

    private Map<String, Object> convertHeaders(Map<String, Object> headers, Map<String, Object> swagger2) {
        Map<String, Object> result = new LinkedHashMap<>();
        if (headers == null) {
            return result;
        }
        for (Map.Entry<String, Object> headerEntry : headers.entrySet()) {
            Map<String, Object> header = mapValue(headerEntry.getValue());
            if (header == null) {
                result.put(headerEntry.getKey(), headerEntry.getValue());
                continue;
            }
            Map<String, Object> converted = new LinkedHashMap<>(header);
            Object schema = converted.remove("schema");
            Object type = converted.remove("type");
            Object format = converted.remove("format");
            Object items = converted.remove("items");
            Object enumValues = converted.remove("enum");
            Object defaultValue = converted.remove("default");
            if (schema != null) {
                converted.put("schema", convertSchema(schema, swagger2));
            } else {
                Map<String, Object> headerSchema = new LinkedHashMap<>();
                putIfNotNull(headerSchema, "type", type);
                putIfNotNull(headerSchema, "format", format);
                putIfNotNull(headerSchema, "items", items instanceof Map<?, ?> ? convertSchema(items, swagger2) : items);
                putIfNotNull(headerSchema, "enum", enumValues);
                putIfNotNull(headerSchema, "default", defaultValue);
                if (!headerSchema.isEmpty()) {
                    converted.put("schema", headerSchema);
                }
            }
            result.put(headerEntry.getKey(), converted);
        }
        return result;
    }

    private void applyResponseExamples(Map<String, Object> content, Map<String, Object> examples) {
        if (examples == null || examples.isEmpty()) {
            return;
        }
        for (Map.Entry<String, Object> example : examples.entrySet()) {
            Map<String, Object> mediaType = mapValue(content.get(example.getKey()));
            if (mediaType != null) {
                mediaType.put("example", example.getValue());
            }
        }
    }

    private Map<String, Object> normalizeComponents(Map<String, Object> swagger2) {
        Map<String, Object> components = new LinkedHashMap<>();
        Map<String, Object> definitions = mapValue(swagger2.get("definitions"));
        if (definitions != null && !definitions.isEmpty()) {
            Map<String, Object> schemas = new LinkedHashMap<>();
            for (Map.Entry<String, Object> definition : definitions.entrySet()) {
                schemas.put(definition.getKey(), convertSchema(definition.getValue(), swagger2));
            }
            components.put("schemas", schemas);
        }
        Map<String, Object> responses = mapValue(swagger2.get("responses"));
        if (responses != null && !responses.isEmpty()) {
            Map<String, Object> convertedResponses = new LinkedHashMap<>();
            for (Map.Entry<String, Object> response : responses.entrySet()) {
                convertedResponses.put(response.getKey(), convertResponse(response.getValue(), null, swagger2));
            }
            components.put("responses", convertedResponses);
        }
        Map<String, Object> parameters = mapValue(swagger2.get("parameters"));
        if (parameters != null && !parameters.isEmpty()) {
            Map<String, Object> convertedParameters = new LinkedHashMap<>();
            for (Map.Entry<String, Object> parameter : parameters.entrySet()) {
                Map<String, Object> resolved = resolveParameter(mapValue(parameter.getValue()), swagger2);
                if (resolved != null && !"body".equals(resolved.get("in"))) {
                    convertedParameters.put(parameter.getKey(), convertParameters(List.of(resolved), swagger2).get(0));
                }
            }
            if (!convertedParameters.isEmpty()) {
                components.put("parameters", convertedParameters);
            }
        }
        Map<String, Object> securityDefinitions = mapValue(swagger2.get("securityDefinitions"));
        if (securityDefinitions != null && !securityDefinitions.isEmpty()) {
            components.put("securitySchemes", convertSecuritySchemes(securityDefinitions));
        }
        return components;
    }

    private Map<String, Object> convertSecuritySchemes(Map<String, Object> securityDefinitions) {
        Map<String, Object> result = new LinkedHashMap<>();
        for (Map.Entry<String, Object> entry : securityDefinitions.entrySet()) {
            Map<String, Object> scheme = mapValue(entry.getValue());
            if (scheme == null) {
                result.put(entry.getKey(), entry.getValue());
                continue;
            }
            Map<String, Object> converted = new LinkedHashMap<>();
            String type = stringValue(scheme.get("type"));
            if ("apiKey".equals(type)) {
                converted.put("type", "apiKey");
                converted.put("name", scheme.getOrDefault("name", "Authorization"));
                converted.put("in", scheme.getOrDefault("in", "header"));
            } else if ("oauth2".equals(type)) {
                converted.put("type", "oauth2");
                converted.put("flows", oauth2Flows(scheme));
            } else {
                converted.putAll(scheme);
            }
            result.put(entry.getKey(), converted);
        }
        return result;
    }

    private Map<String, Object> oauth2Flows(Map<String, Object> scheme) {
        Map<String, Object> flow = new LinkedHashMap<>();
        copyIfPresent(scheme, flow, "authorizationUrl");
        copyIfPresent(scheme, flow, "tokenUrl");
        flow.put("scopes", scheme.getOrDefault("scopes", Map.of()));
        String flowName = switch (stringValue(scheme.get("flow"))) {
            case "accessCode" -> "authorizationCode";
            case "application" -> "clientCredentials";
            case "password" -> "password";
            default -> "implicit";
        };
        return Map.of(flowName, flow);
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> convertSchema(Object schemaObject, Map<String, Object> swagger2) {
        if (!(schemaObject instanceof Map<?, ?> schemaMap)) {
            return new LinkedHashMap<>();
        }
        Map<String, Object> schema = new LinkedHashMap<>((Map<String, Object>) schemaMap);
        Object ref = schema.remove("$ref");
        if (ref instanceof String refValue) {
            schema.put("$ref", convertComponentRef(refValue));
        }
        if ("file".equals(schema.get("type"))) {
            schema.put("type", "string");
            schema.put("format", "binary");
        }
        if (schema.containsKey("properties")) {
            Map<String, Object> properties = mapValue(schema.get("properties"));
            Map<String, Object> convertedProperties = new LinkedHashMap<>();
            if (properties != null) {
                for (Map.Entry<String, Object> property : properties.entrySet()) {
                    convertedProperties.put(property.getKey(), convertSchema(property.getValue(), swagger2));
                }
            }
            schema.put("properties", convertedProperties);
        }
        if (schema.containsKey("items")) {
            schema.put("items", convertSchema(schema.get("items"), swagger2));
        }
        if (schema.containsKey("additionalProperties")) {
            Object additionalProperties = schema.get("additionalProperties");
            if (additionalProperties instanceof Map<?, ?>) {
                schema.put("additionalProperties", convertSchema(additionalProperties, swagger2));
            }
        }
        convertSchemaListKeyword(schema, "allOf", swagger2);
        convertSchemaListKeyword(schema, "anyOf", swagger2);
        convertSchemaListKeyword(schema, "oneOf", swagger2);
        if (schema.containsKey("not")) {
            schema.put("not", convertSchema(schema.get("not"), swagger2));
        }
        return schema;
    }

    private void convertSchemaListKeyword(Map<String, Object> schema, String keyword, Map<String, Object> swagger2) {
        List<Object> values = listValue(schema.get(keyword));
        if (values == null) {
            return;
        }
        List<Object> converted = new ArrayList<>();
        for (Object value : values) {
            converted.add(convertSchema(value, swagger2));
        }
        schema.put(keyword, converted);
    }

    private Map<String, Object> contentForSchema(Object schema, List<Object> mediaTypes) {
        Map<String, Object> content = new LinkedHashMap<>();
        List<Object> effectiveMediaTypes = mediaTypes == null || mediaTypes.isEmpty()
            ? List.of("application/json")
            : mediaTypes;
        for (Object mediaType : effectiveMediaTypes) {
            Map<String, Object> mediaTypeObject = new LinkedHashMap<>();
            mediaTypeObject.put("schema", schema);
            content.put(String.valueOf(mediaType), mediaTypeObject);
        }
        return content;
    }

    private List<Object> effectiveMediaTypes(Map<String, Object> operation, Map<String, Object> swagger2, String key) {
        List<Object> operationMediaTypes = operation == null ? null : listValue(operation.get(key));
        if (operationMediaTypes != null && !operationMediaTypes.isEmpty()) {
            return operationMediaTypes;
        }
        List<Object> globalMediaTypes = listValue(swagger2.get(key));
        return globalMediaTypes == null ? Collections.emptyList() : globalMediaTypes;
    }

    private List<Object> effectiveFormMediaTypes(Map<String, Object> operation, Map<String, Object> swagger2, boolean hasFile) {
        List<Object> mediaTypes = effectiveMediaTypes(operation, swagger2, "consumes");
        if (mediaTypes == null || mediaTypes.isEmpty()) {
            return List.of(hasFile ? "multipart/form-data" : "application/x-www-form-urlencoded");
        }
        return mediaTypes;
    }

    private Map<String, Object> resolveParameter(Map<String, Object> parameter, Map<String, Object> swagger2) {
        if (parameter == null) {
            return null;
        }
        Object ref = parameter.get("$ref");
        if (!(ref instanceof String refValue) || !refValue.startsWith("#/parameters/")) {
            return parameter;
        }
        String parameterName = decodeRefName(refValue.substring("#/parameters/".length()));
        Map<String, Object> parameters = mapValue(swagger2.get("parameters"));
        Map<String, Object> resolved = parameters == null ? null : mapValue(parameters.get(parameterName));
        return resolved == null ? parameter : resolved;
    }

    private String convertComponentRef(String refValue) {
        return refValue
            .replace("#/definitions/", "#/components/schemas/")
            .replace("#/parameters/", "#/components/parameters/")
            .replace("#/responses/", "#/components/responses/")
            .replace("#/securityDefinitions/", "#/components/securitySchemes/");
    }

    private String decodeRefName(String value) {
        return value.replace("~1", "/").replace("~0", "~");
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> mapValue(Object value) {
        return value instanceof Map<?, ?> ? (Map<String, Object>) value : null;
    }

    @SuppressWarnings("unchecked")
    private List<Object> listValue(Object value) {
        return value instanceof List<?> ? (List<Object>) value : null;
    }

    @SuppressWarnings("unchecked")
    private List<Map<String, Object>> listOfMaps(Object value) {
        if (!(value instanceof List<?> list)) {
            return List.of();
        }
        List<Map<String, Object>> result = new ArrayList<>();
        for (Object item : list) {
            if (item instanceof Map<?, ?> map) {
                result.add((Map<String, Object>) map);
            }
        }
        return result;
    }

    private String firstString(List<Object> values, String fallback) {
        if (values == null || values.isEmpty()) {
            return fallback;
        }
        return String.valueOf(values.get(0));
    }

    private String stringValue(Object value) {
        return value == null ? null : String.valueOf(value);
    }

    private void copyIfPresent(Map<String, Object> source, Map<String, Object> target, String key) {
        if (source.containsKey(key)) {
            target.put(key, source.get(key));
        }
    }

    private void moveIfPresent(Map<String, Object> source, Map<String, Object> target, String key) {
        if (source.containsKey(key)) {
            target.put(key, source.remove(key));
        }
    }

    private void putIfNotNull(Map<String, Object> target, String key, Object value) {
        if (value != null) {
            target.put(key, value);
        }
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> deepCopyMap(Map<String, Object> source) {
        Map<String, Object> result = new LinkedHashMap<>();
        for (Map.Entry<String, Object> entry : source.entrySet()) {
            result.put(entry.getKey(), deepCopyValue(entry.getValue()));
        }
        return result;
    }

    @SuppressWarnings("unchecked")
    private Object deepCopyValue(Object value) {
        if (value instanceof Map<?, ?> map) {
            return deepCopyMap((Map<String, Object>) map);
        }
        if (value instanceof List<?> list) {
            List<Object> result = new ArrayList<>();
            for (Object item : list) {
                result.add(deepCopyValue(item));
            }
            return result;
        }
        return value;
    }
}
