package com.example.swaggertranslation.service;

import com.example.swaggertranslation.dto.ProjectDtos.ProjectCreateRequest;
import com.example.swaggertranslation.dto.ProjectDtos.ProjectUpdateRequest;
import com.example.swaggertranslation.entity.Project;
import java.util.List;

public interface ProjectService {

    List<Project> listProjects();

    Project getProject(Long id);

    Project createProject(ProjectCreateRequest request);

    Project updateProject(Long id, ProjectUpdateRequest request);

    void deleteProject(Long id);
}
