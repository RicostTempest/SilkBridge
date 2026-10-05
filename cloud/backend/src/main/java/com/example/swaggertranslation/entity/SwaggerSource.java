package com.example.swaggertranslation.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableField;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableLogic;
import com.baomidou.mybatisplus.annotation.TableName;
import com.fasterxml.jackson.annotation.JsonIgnore;
import java.time.LocalDateTime;

@TableName("st_swagger_source")
public class SwaggerSource {

    @TableId(type = IdType.AUTO)
    private Long id;
    private Long projectId;
    private String name;
    private String url;
    private String authHeader;
    private Boolean enabled;
    private Integer weight;
    private String routePrefix;
    private String sourceType;
    private String cachePolicy;
    private String authenticatorType;
    private String ssoSessionUrl;
    private String ssoTokenUrl;
    private String ssoAppId;
    private String ssoSessionAccountField;
    private String ssoSessionAppIdField;
    private String ssoSessionCodeJsonPath;
    private String ssoTokenSessionCodeField;
    private String ssoTokenAppIdField;
    private String ssoTokenJsonPath;
    @JsonIgnore
    private String cachedSwaggerJson;
    private LocalDateTime cachedAt;
    private String lastFetchStatus;
    private String lastFetchError;
    private Integer failCount;
    private LocalDateTime lastHeartbeatAt;
    private String lastHeartbeatStatus;
    private LocalDateTime lastFetchedAt;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
    @TableLogic
    @TableField("deleted")
    private Integer deleted;

    public Long getId() {
        return id;
    }

    public void setId(Long id) {
        this.id = id;
    }

    public Long getProjectId() {
        return projectId;
    }

    public void setProjectId(Long projectId) {
        this.projectId = projectId;
    }

    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public String getUrl() {
        return url;
    }

    public void setUrl(String url) {
        this.url = url;
    }

    public String getAuthHeader() {
        return authHeader;
    }

    public void setAuthHeader(String authHeader) {
        this.authHeader = authHeader;
    }

    public Boolean getEnabled() {
        return enabled;
    }

    public void setEnabled(Boolean enabled) {
        this.enabled = enabled;
    }

    public Integer getWeight() {
        return weight;
    }

    public void setWeight(Integer weight) {
        this.weight = weight;
    }

    public String getRoutePrefix() {
        return routePrefix;
    }

    public void setRoutePrefix(String routePrefix) {
        this.routePrefix = routePrefix;
    }

    public String getSourceType() {
        return sourceType;
    }

    public void setSourceType(String sourceType) {
        this.sourceType = sourceType;
    }

    public String getCachePolicy() {
        return cachePolicy;
    }

    public void setCachePolicy(String cachePolicy) {
        this.cachePolicy = cachePolicy;
    }

    /** @return 来源认证器类型 */
    public String getAuthenticatorType() {
        return authenticatorType;
    }

    /** @param authenticatorType 来源认证器类型 */
    public void setAuthenticatorType(String authenticatorType) {
        this.authenticatorType = authenticatorType;
    }

    /** @return SSO Session 地址 */
    public String getSsoSessionUrl() {
        return ssoSessionUrl;
    }

    /** @param ssoSessionUrl SSO Session 地址 */
    public void setSsoSessionUrl(String ssoSessionUrl) {
        this.ssoSessionUrl = ssoSessionUrl;
    }

    /** @return SSO Token 地址 */
    public String getSsoTokenUrl() {
        return ssoTokenUrl;
    }

    /** @param ssoTokenUrl SSO Token 地址 */
    public void setSsoTokenUrl(String ssoTokenUrl) {
        this.ssoTokenUrl = ssoTokenUrl;
    }

    /** @return SSO 应用标识 */
    public String getSsoAppId() {
        return ssoAppId;
    }

    /** @param ssoAppId SSO 应用标识 */
    public void setSsoAppId(String ssoAppId) {
        this.ssoAppId = ssoAppId;
    }

    /** @return Session 请求账号字段 */
    public String getSsoSessionAccountField() {
        return ssoSessionAccountField;
    }

    /** @param ssoSessionAccountField Session 请求账号字段 */
    public void setSsoSessionAccountField(String ssoSessionAccountField) {
        this.ssoSessionAccountField = ssoSessionAccountField;
    }

    /** @return Session 请求 App ID 字段 */
    public String getSsoSessionAppIdField() {
        return ssoSessionAppIdField;
    }

    /** @param ssoSessionAppIdField Session 请求 App ID 字段 */
    public void setSsoSessionAppIdField(String ssoSessionAppIdField) {
        this.ssoSessionAppIdField = ssoSessionAppIdField;
    }

    /** @return Session Code 响应取值路径 */
    public String getSsoSessionCodeJsonPath() {
        return ssoSessionCodeJsonPath;
    }

    /** @param ssoSessionCodeJsonPath Session Code 响应取值路径 */
    public void setSsoSessionCodeJsonPath(String ssoSessionCodeJsonPath) {
        this.ssoSessionCodeJsonPath = ssoSessionCodeJsonPath;
    }

    /** @return Token 请求 Session Code 字段 */
    public String getSsoTokenSessionCodeField() {
        return ssoTokenSessionCodeField;
    }

    /** @param ssoTokenSessionCodeField Token 请求 Session Code 字段 */
    public void setSsoTokenSessionCodeField(String ssoTokenSessionCodeField) {
        this.ssoTokenSessionCodeField = ssoTokenSessionCodeField;
    }

    /** @return Token 请求 App ID 字段 */
    public String getSsoTokenAppIdField() {
        return ssoTokenAppIdField;
    }

    /** @param ssoTokenAppIdField Token 请求 App ID 字段 */
    public void setSsoTokenAppIdField(String ssoTokenAppIdField) {
        this.ssoTokenAppIdField = ssoTokenAppIdField;
    }

    /** @return Token 响应取值路径 */
    public String getSsoTokenJsonPath() {
        return ssoTokenJsonPath;
    }

    /** @param ssoTokenJsonPath Token 响应取值路径 */
    public void setSsoTokenJsonPath(String ssoTokenJsonPath) {
        this.ssoTokenJsonPath = ssoTokenJsonPath;
    }

    public String getCachedSwaggerJson() {
        return cachedSwaggerJson;
    }

    public void setCachedSwaggerJson(String cachedSwaggerJson) {
        this.cachedSwaggerJson = cachedSwaggerJson;
    }

    public LocalDateTime getCachedAt() {
        return cachedAt;
    }

    public void setCachedAt(LocalDateTime cachedAt) {
        this.cachedAt = cachedAt;
    }

    public String getLastFetchStatus() {
        return lastFetchStatus;
    }

    public void setLastFetchStatus(String lastFetchStatus) {
        this.lastFetchStatus = lastFetchStatus;
    }

    public String getLastFetchError() {
        return lastFetchError;
    }

    public void setLastFetchError(String lastFetchError) {
        this.lastFetchError = lastFetchError;
    }

    public Integer getFailCount() {
        return failCount;
    }

    public void setFailCount(Integer failCount) {
        this.failCount = failCount;
    }

    public LocalDateTime getLastHeartbeatAt() {
        return lastHeartbeatAt;
    }

    public void setLastHeartbeatAt(LocalDateTime lastHeartbeatAt) {
        this.lastHeartbeatAt = lastHeartbeatAt;
    }

    public String getLastHeartbeatStatus() {
        return lastHeartbeatStatus;
    }

    public void setLastHeartbeatStatus(String lastHeartbeatStatus) {
        this.lastHeartbeatStatus = lastHeartbeatStatus;
    }

    public LocalDateTime getLastFetchedAt() {
        return lastFetchedAt;
    }

    public void setLastFetchedAt(LocalDateTime lastFetchedAt) {
        this.lastFetchedAt = lastFetchedAt;
    }

    public LocalDateTime getCreatedAt() {
        return createdAt;
    }

    public void setCreatedAt(LocalDateTime createdAt) {
        this.createdAt = createdAt;
    }

    public LocalDateTime getUpdatedAt() {
        return updatedAt;
    }

    public void setUpdatedAt(LocalDateTime updatedAt) {
        this.updatedAt = updatedAt;
    }

    public Integer getDeleted() {
        return deleted;
    }

    public void setDeleted(Integer deleted) {
        this.deleted = deleted;
    }
}
