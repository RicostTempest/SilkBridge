/**
 * @author xiesong
 * @date 2026-06-01
 * @description 提供内置 Swagger2 示例文档用于转换调试
 */
package com.example.swaggertranslation.swagger;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.springframework.stereotype.Component;

@Component
public class SwaggerExampleCatalog {

    public List<Map<String, String>> listExamples() {
        return List.of(
            Map.of("id", "basic-crud", "name", "基础 CRUD JSON 接口"),
            Map.of("id", "form-upload", "name", "表单提交与文件上传"),
            Map.of("id", "security-common", "name", "鉴权、响应头与示例")
        );
    }

    public Map<String, Object> getExample(String id) {
        return switch (id) {
            case "basic-crud" -> basicCrud();
            case "form-upload" -> formUpload();
            case "security-common" -> securityCommon();
            default -> throw new IllegalArgumentException("示例不存在: " + id);
        };
    }

    private Map<String, Object> basicCrud() {
        Map<String, Object> swagger = base("基础 CRUD JSON 接口");
        swagger.put("consumes", List.of("application/json"));
        swagger.put("produces", List.of("application/json"));
        swagger.put("paths", Map.of(
            "/users", Map.of(
                "get", Map.of(
                    "summary", "分页查询用户",
                    "parameters", List.of(
                        Map.of("name", "page", "in", "query", "type", "integer", "format", "int32", "default", 1),
                        Map.of("name", "size", "in", "query", "type", "integer", "format", "int32", "default", 20),
                        Map.of("name", "roles", "in", "query", "type", "array", "items", Map.of("type", "string"), "collectionFormat", "multi")
                    ),
                    "responses", Map.of("200", Map.of("description", "OK", "schema", Map.of("$ref", "#/definitions/UserPage")))
                ),
                "post", Map.of(
                    "summary", "创建用户",
                    "parameters", List.of(Map.of(
                        "name", "body",
                        "in", "body",
                        "required", true,
                        "schema", Map.of("$ref", "#/definitions/UserCreateRequest")
                    )),
                    "responses", Map.of("200", Map.of("description", "OK", "schema", Map.of("$ref", "#/definitions/User")))
                )
            ),
            "/users/{id}", Map.of(
                "parameters", List.of(Map.of("name", "tenantId", "in", "header", "type", "string", "required", true)),
                "get", Map.of(
                    "summary", "查看用户详情",
                    "parameters", List.of(Map.of("name", "id", "in", "path", "type", "integer", "format", "int64", "required", true)),
                    "responses", Map.of("200", Map.of("description", "OK", "schema", Map.of("$ref", "#/definitions/User")))
                )
            )
        ));
        swagger.put("definitions", Map.of(
            "UserCreateRequest", Map.of(
                "type", "object",
                "required", List.of("name", "email"),
                "properties", Map.of(
                    "name", Map.of("type", "string", "description", "姓名"),
                    "email", Map.of("type", "string", "format", "email"),
                    "roles", Map.of("type", "array", "items", Map.of("type", "string"))
                )
            ),
            "User", Map.of(
                "type", "object",
                "properties", Map.of(
                    "id", Map.of("type", "integer", "format", "int64"),
                    "name", Map.of("type", "string"),
                    "createdAt", Map.of("type", "string", "format", "date-time")
                )
            ),
            "UserPage", Map.of(
                "type", "object",
                "properties", Map.of(
                    "total", Map.of("type", "integer", "format", "int64"),
                    "records", Map.of("type", "array", "items", Map.of("$ref", "#/definitions/User"))
                )
            )
        ));
        return swagger;
    }

    private Map<String, Object> formUpload() {
        Map<String, Object> swagger = base("表单提交与文件上传");
        swagger.put("paths", Map.of(
            "/login", Map.of(
                "post", Map.of(
                    "summary", "账号密码登录",
                    "consumes", List.of("application/x-www-form-urlencoded"),
                    "parameters", List.of(
                        Map.of("name", "username", "in", "formData", "type", "string", "required", true),
                        Map.of("name", "password", "in", "formData", "type", "string", "format", "password", "required", true)
                    ),
                    "responses", Map.of("200", Map.of("description", "OK", "schema", Map.of("$ref", "#/definitions/LoginResult")))
                )
            ),
            "/files", Map.of(
                "post", Map.of(
                    "summary", "上传文件",
                    "consumes", List.of("multipart/form-data"),
                    "parameters", List.of(
                        Map.of("name", "file", "in", "formData", "type", "file", "required", true, "description", "待上传文件"),
                        Map.of("name", "bizType", "in", "formData", "type", "string", "required", true),
                        Map.of("name", "tags", "in", "formData", "type", "array", "items", Map.of("type", "string"), "collectionFormat", "multi")
                    ),
                    "responses", Map.of("200", Map.of("description", "OK", "schema", Map.of("$ref", "#/definitions/FileInfo")))
                )
            )
        ));
        swagger.put("definitions", Map.of(
            "LoginResult", Map.of("type", "object", "properties", Map.of("token", Map.of("type", "string"))),
            "FileInfo", Map.of("type", "object", "properties", Map.of(
                "id", Map.of("type", "string"),
                "url", Map.of("type", "string")
            ))
        ));
        return swagger;
    }

    private Map<String, Object> securityCommon() {
        Map<String, Object> swagger = base("鉴权、响应头与示例");
        swagger.put("produces", List.of("application/json"));
        swagger.put("securityDefinitions", Map.of(
            "BearerAuth", Map.of("type", "apiKey", "name", "Authorization", "in", "header")
        ));
        swagger.put("paths", Map.of(
            "/orders/{id}", Map.of(
                "get", Map.of(
                    "summary", "订单详情",
                    "security", List.of(Map.of("BearerAuth", List.of())),
                    "parameters", List.of(Map.of("name", "id", "in", "path", "type", "string", "required", true)),
                    "responses", Map.of(
                        "200", Map.of(
                            "description", "OK",
                            "headers", Map.of("X-Trace-Id", Map.of("type", "string", "description", "链路追踪 ID")),
                            "examples", Map.of("application/json", Map.of("id", "O20260601001", "status", "PAID")),
                            "schema", Map.of("$ref", "#/definitions/Order")
                        ),
                        "404", Map.of("description", "订单不存在")
                    )
                )
            )
        ));
        swagger.put("definitions", Map.of(
            "Order", Map.of("type", "object", "properties", Map.of(
                "id", Map.of("type", "string"),
                "status", Map.of("type", "string", "enum", List.of("CREATED", "PAID", "CLOSED")),
                "amount", Map.of("type", "number", "format", "double")
            ))
        ));
        return swagger;
    }

    private Map<String, Object> base(String title) {
        Map<String, Object> swagger = new LinkedHashMap<>();
        swagger.put("swagger", "2.0");
        swagger.put("info", Map.of("title", title, "version", "1.0.0"));
        swagger.put("host", "example.local");
        swagger.put("basePath", "/api");
        swagger.put("schemes", List.of("https"));
        return swagger;
    }
}
