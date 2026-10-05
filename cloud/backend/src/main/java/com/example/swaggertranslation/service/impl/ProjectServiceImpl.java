package com.example.swaggertranslation.service.impl;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.example.swaggertranslation.dto.ProjectDtos.ProjectCreateRequest;
import com.example.swaggertranslation.dto.ProjectDtos.ProjectUpdateRequest;
import com.example.swaggertranslation.entity.Project;
import com.example.swaggertranslation.mapper.ProjectMapper;
import com.example.swaggertranslation.service.ProjectService;
import java.time.LocalDateTime;
import java.util.List;
import org.springframework.stereotype.Service;

@Service
public class ProjectServiceImpl implements ProjectService {

    private final ProjectMapper projectMapper;

    public ProjectServiceImpl(ProjectMapper projectMapper) {
        this.projectMapper = projectMapper;
    }

    @Override
    public List<Project> listProjects() {
        return projectMapper.selectList(new LambdaQueryWrapper<Project>().orderByDesc(Project::getUpdatedAt));
    }

    @Override
    public Project getProject(Long id) {
        Project project = projectMapper.selectById(id);
        if (project == null) {
            throw new IllegalArgumentException("项目不存在: " + id);
        }
        return project;
    }

    @Override
    public Project createProject(ProjectCreateRequest request) {
        Project project = new Project();
        project.setName(request.name());
        project.setDescription(request.description());
        project.setBasePath(request.basePath());
        project.setHeaderFilters(request.headerFilters());
        project.setCreatedAt(LocalDateTime.now());
        project.setUpdatedAt(LocalDateTime.now());
        projectMapper.insert(project);
        return project;
    }

    @Override
    public Project updateProject(Long id, ProjectUpdateRequest request) {
        Project project = getProject(id);
        project.setName(request.name());
        project.setDescription(request.description());
        project.setBasePath(request.basePath());
        if (request.headerFilters() != null) {
            project.setHeaderFilters(request.headerFilters());
        }
        project.setUpdatedAt(LocalDateTime.now());
        projectMapper.updateById(project);
        return getProject(id);
    }

    @Override
    public void deleteProject(Long id) {
        projectMapper.deleteById(id);
    }
}
