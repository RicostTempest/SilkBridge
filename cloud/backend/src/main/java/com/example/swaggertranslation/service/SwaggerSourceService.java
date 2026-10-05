package com.example.swaggertranslation.service;

import com.example.swaggertranslation.dto.SwaggerDtos.MergeRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.MergeResult;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyResponse;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceCreateRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceInspectRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceUpdateRequest;
import com.example.swaggertranslation.entity.SwaggerSource;
import java.util.List;
import java.util.Map;

public interface SwaggerSourceService {

    List<SwaggerSource> listSources(Long projectId);

    List<SwaggerSource> heartbeatSources(Long projectId);

    SwaggerSource createSource(Long projectId, SourceCreateRequest request);

    SwaggerSource updateSource(Long projectId, Long sourceId, SourceUpdateRequest request);

    Map<String, Object> inspectSource(Long projectId, SourceInspectRequest request);

    void deleteSource(Long projectId, Long sourceId);

    MergeResult mergeProject(Long projectId, MergeRequest request);

    Map<String, Object> fetchSingle(Long projectId, Long sourceId, MergeRequest request);

    Map<String, Object> swagger2Json(Long projectId, Long sourceId, boolean refresh, MergeRequest request);

    Map<String, Object> swagger3Json(Long projectId, Long sourceId, boolean refresh, MergeRequest request);

    DebugProxyResponse proxyRequest(Long projectId, DebugProxyRequest request);
}
