package com.example.swaggertranslation.service.impl;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;
import static org.springframework.test.web.client.match.MockRestRequestMatchers.method;
import static org.springframework.test.web.client.match.MockRestRequestMatchers.requestTo;
import static org.springframework.test.web.client.response.MockRestResponseCreators.withSuccess;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyResponse;
import com.example.swaggertranslation.entity.Project;
import com.example.swaggertranslation.entity.SwaggerSource;
import com.example.swaggertranslation.mapper.ProjectMapper;
import com.example.swaggertranslation.mapper.SwaggerSourceMapper;
import com.example.swaggertranslation.swagger.OpenApiSoftMerger;
import com.example.swaggertranslation.swagger.Swagger2ToOpenApi3Converter;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.springframework.http.HttpHeaders;
import org.springframework.http.HttpMethod;
import org.springframework.http.MediaType;
import org.springframework.test.web.client.MockRestServiceServer;
import org.springframework.web.client.RestClient;

class SwaggerSourceServiceImplTest {

    private ProjectMapper projectMapper;
    private SwaggerSourceMapper sourceMapper;
    private MockRestServiceServer server;
    private SwaggerSourceServiceImpl service;

    @BeforeEach
    void setUp() {
        projectMapper = mock(ProjectMapper.class);
        sourceMapper = mock(SwaggerSourceMapper.class);
        RestClient.Builder builder = RestClient.builder();
        server = MockRestServiceServer.bindTo(builder).build();
        service = new SwaggerSourceServiceImpl(
            projectMapper,
            sourceMapper,
            builder,
            new ObjectMapper(),
            mock(Swagger2ToOpenApi3Converter.class),
            mock(OpenApiSoftMerger.class),
            500
        );
    }

    @Test
    void proxyRequest_allowsGetWithoutBody() {
        Project project = new Project();
        project.setId(1L);

        SwaggerSource source = new SwaggerSource();
        source.setId(2L);
        source.setProjectId(1L);
        source.setUrl("http://example.com");

        when(projectMapper.selectById(1L)).thenReturn(project);
        when(sourceMapper.selectOne(org.mockito.ArgumentMatchers.<LambdaQueryWrapper<SwaggerSource>>any())).thenReturn(source);

        server.expect(requestTo("http://example.com/health?q=1"))
            .andExpect(method(HttpMethod.GET))
            .andExpect(request -> {
                assertThat(request.getHeaders().getContentType()).isNull();
                assertThat(request.getHeaders().getFirst("X-Debug")).isEqualTo("1");
            })
            .andRespond(withSuccess("{\"ok\":true}", MediaType.APPLICATION_JSON));

        DebugProxyResponse response = service.proxyRequest(
            1L,
            new DebugProxyRequest(2L, "GET", "/health", Map.of("q", "1"), Map.of("X-Debug", "1"), null)
        );

        assertThat(response.status()).isEqualTo(200);
        assertThat(response.body()).isEqualTo("{\"ok\":true}");
        assertThat(response.headers().get(HttpHeaders.CONTENT_TYPE)).contains(MediaType.APPLICATION_JSON_VALUE);
        server.verify();
    }

    @Test
    void swagger2Json_repairsUnquotedSwaggerExampleValues() {
        SwaggerSource source = new SwaggerSource();
        source.setProjectId(1L);
        source.setUrl("http://example.com/v2/api-docs");

        when(sourceMapper.selectOne(org.mockito.ArgumentMatchers.<LambdaQueryWrapper<SwaggerSource>>any())).thenReturn(source);

        server.expect(requestTo("http://example.com/v2/api-docs"))
            .andExpect(method(HttpMethod.GET))
            .andRespond(withSuccess(
                "{\"swagger\":\"2.0\",\"paths\":{},\"definitions\":{"
                    + "\"SeriesItem\":{\"properties\":{"
                    + "\"name\":{\"type\":\"array\",\"example\":[否,是],\"items\":{\"type\":\"string\"}},"
                    + "\"enabled\":{\"type\":\"boolean\",\"example\":true},"
                    + "\"count\":{\"type\":\"integer\",\"example\":3}}}}}",
                MediaType.APPLICATION_JSON
            ));

        Map<String, Object> document = service.swagger2Json(1L, 5L, false, null);
        Map<String, Object> definitions = (Map<String, Object>) document.get("definitions");
        Map<String, Object> seriesItem = (Map<String, Object>) definitions.get("SeriesItem");
        Map<String, Object> properties = (Map<String, Object>) seriesItem.get("properties");
        Map<String, Object> name = (Map<String, Object>) properties.get("name");
        Map<String, Object> enabled = (Map<String, Object>) properties.get("enabled");
        Map<String, Object> count = (Map<String, Object>) properties.get("count");

        assertThat(name.get("example")).isEqualTo(List.of("否", "是"));
        assertThat(enabled.get("example")).isEqualTo(true);
        assertThat(count.get("example")).isEqualTo(3);
        server.verify();
    }

    @Test
    void swagger2Json_doesNotAlterAlreadyValidJsonStrings() {
        SwaggerSource source = new SwaggerSource();
        source.setProjectId(1L);
        source.setUrl("http://example.com/v2/api-docs");

        when(sourceMapper.selectOne(org.mockito.ArgumentMatchers.<LambdaQueryWrapper<SwaggerSource>>any())).thenReturn(source);

        server.expect(requestTo("http://example.com/v2/api-docs"))
            .andExpect(method(HttpMethod.GET))
            .andRespond(withSuccess(
                "{\"swagger\":\"2.0\",\"paths\":{},\"info\":{\"description\":\"a,b\"}}",
                MediaType.APPLICATION_JSON
            ));

        Map<String, Object> document = service.swagger2Json(1L, 5L, false, null);

        assertThat(((Map<String, Object>) document.get("info")).get("description")).isEqualTo("a,b");
        server.verify();
    }
}
