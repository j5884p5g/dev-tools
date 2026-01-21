use crate::message::Message;
use crate::model::{AppState, Tab};
use crate::theme::{
    get_colors, CardStyle, ItemStyle, SecondaryButtonStyle, TextInputStyle, ThemeMode, ToggleStyle,
};
use iced::widget::{
    button, checkbox, column, container, row, scrollable, text, text_editor, text_input, Column, Row, Space,
};
use iced::{Alignment, Color, Element, Font, Length, Theme};
use iced_aw::core::icons::bootstrap::{icon_to_text, Bootstrap};
use iced_aw::modal;

/// Build the shutdown overlay view
pub fn build_shutdown_view(theme_mode: ThemeMode) -> Element<'static, Message> {
    let colors = get_colors(theme_mode);
    
    container(
        column![
            text("Shutting down...")
                .size(18)
                .style(iced::theme::Text::Color(colors.text_primary)),
            Space::with_height(12),
            text("Cleaning up sbt servers...")
                .size(13)
                .style(iced::theme::Text::Color(colors.text_secondary)),
        ]
        .spacing(0)
        .align_items(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x()
    .center_y()
    .style(iced::theme::Container::Custom(Box::new(
        move |_theme: &Theme| iced::widget::container::Appearance {
            text_color: Some(colors.text_primary),
            background: Some(iced::Background::Color(colors.bg_primary)),
            border: iced::Border::default(),
            shadow: Default::default(),
        },
    )))
    .into()
}

pub fn build_view<'a>(
    state: &'a AppState,
    theme_mode: ThemeMode,
    terminal_content: &'a text_editor::Content,
    docker_logs_content: &'a text_editor::Content,
) -> Element<'a, Message> {
    let colors = get_colors(theme_mode);

    // Header with title and theme toggle
    let header = build_header(theme_mode);

    // Tab bar
    let tab_bar = build_tab_bar(state.current_tab, theme_mode);

    // Tab content
    let content: Element<Message> = match state.current_tab {
        Tab::Projects => build_projects_tab(state, theme_mode, terminal_content),
        Tab::Docker => build_docker_tab(state, theme_mode, docker_logs_content),
        Tab::Database => build_database_tab(state, theme_mode),
    };

    let main_content = column![
        header,
        Space::with_height(8),
        tab_bar,
        Space::with_height(12),
        content,
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill);

    container(main_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([12, 16, 12, 16])
        .style(iced::theme::Container::Custom(Box::new(
            move |_theme: &Theme| iced::widget::container::Appearance {
                text_color: Some(colors.text_primary),
                background: Some(iced::Background::Color(colors.bg_primary)),
                border: iced::Border::default(),
                shadow: Default::default(),
            },
        )))
        .into()
}

fn build_header(theme_mode: ThemeMode) -> Element<'static, Message> {
    let colors = get_colors(theme_mode);

    container(
        row![
            row![
                icon_to_text(Bootstrap::CodeSlash)
                    .size(24.0)
                    .style(iced::theme::Text::Color(colors.cosmic_accent)),
                Space::with_width(10),
                text("Dev Tools")
                    .size(22)
                    .style(iced::theme::Text::Color(colors.text_primary)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
            Space::with_width(Length::Fill),
            row![
                text(if theme_mode == ThemeMode::Dark {
                    "Dark"
                } else {
                    "Light"
                })
                .size(11)
                .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_width(6),
                checkbox("", theme_mode == ThemeMode::Light)
                    .on_toggle(|_| Message::ToggleTheme)
                    .style(iced::theme::Checkbox::Custom(Box::new(ToggleStyle {
                        mode: theme_mode
                    }))),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        ]
        .spacing(0)
        .align_items(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([8, 12])
    .into()
}

fn build_tab_bar(current_tab: Tab, theme_mode: ThemeMode) -> Element<'static, Message> {
    let colors = get_colors(theme_mode);

    let tabs: Vec<Element<Message>> = Tab::all()
        .into_iter()
        .map(|tab| {
            let is_active = tab == current_tab;
            let icon = match tab {
                Tab::Projects => Bootstrap::FolderFill,
                Tab::Docker => Bootstrap::Box,
                Tab::Database => Bootstrap::DatabaseFill,
            };

            let tab_button = button(
                row![
                    icon_to_text(icon).size(14.0).style(iced::theme::Text::Color(
                        if is_active {
                            colors.cosmic_accent
                        } else {
                            colors.text_secondary
                        }
                    )),
                    Space::with_width(8),
                    text(tab.title()).size(14).style(iced::theme::Text::Color(
                        if is_active {
                            colors.text_primary
                        } else {
                            colors.text_secondary
                        }
                    )),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .style(iced::theme::Button::Custom(Box::new(TabButtonStyle {
                mode: theme_mode,
                is_active,
            })))
            .on_press(Message::TabSelected(tab))
            .padding([10, 20]);

            tab_button.into()
        })
        .collect();

    container(
        row(tabs)
            .spacing(4)
            .align_items(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([4, 8])
    .style(iced::theme::Container::Custom(Box::new(CardStyle {
        mode: theme_mode,
    })))
    .into()
}

// ============== PROJECTS TAB ==============

fn build_projects_tab<'a>(
    state: &'a AppState,
    theme_mode: ThemeMode,
    terminal_content: &'a text_editor::Content,
) -> Element<'a, Message> {
    // Left panel - Project list
    let left_panel = build_projects_list_panel(state, theme_mode);

    // Right panel - Project actions and terminal
    let right_panel = build_project_actions_panel(state, theme_mode, terminal_content);

    // Main layout with two panels
    row![
        container(left_panel)
            .width(Length::FillPortion(2))
            .height(Length::Fill),
        Space::with_width(12),
        container(right_panel)
            .width(Length::FillPortion(3))
            .height(Length::Fill),
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn build_projects_list_panel(state: &AppState, theme_mode: ThemeMode) -> Element<'_, Message> {
    let colors = get_colors(theme_mode);
    let projects_state = &state.projects_state;

    // Directory selection row
    let dir_row = row![
        button(
            row![
                icon_to_text(Bootstrap::FolderPlus)
                    .size(12.0)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                Space::with_width(6),
                text("Browse").size(12),
            ]
            .spacing(0)
            .align_items(Alignment::Center)
        )
        .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
            mode: theme_mode
        })))
        .on_press(Message::SelectProjectsDirectory)
        .padding([6, 10]),
        Space::with_width(6),
        button(
            icon_to_text(Bootstrap::ArrowClockwise)
                .size(12.0)
                .style(iced::theme::Text::Color(colors.text_primary))
        )
        .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
            mode: theme_mode
        })))
        .on_press_maybe(if projects_state.projects_dir.is_some() && !projects_state.loading {
            Some(Message::RefreshProjects)
        } else {
            None
        })
        .padding([6, 8]),
    ]
    .spacing(0)
    .align_items(Alignment::Center);

    // Search bar
    let search_bar = text_input("Search...", &projects_state.search_query)
        .on_input(Message::ProjectSearchChanged)
        .width(Length::Fill)
        .padding(8)
        .style(iced::theme::TextInput::Custom(Box::new(TextInputStyle {
            mode: theme_mode,
        })));

    // Projects list
    let projects_content: Element<Message> = if projects_state.loading {
        let pulse = ((state.loading_rotation * 3.0).sin() + 1.0) / 2.0;
        let icon_color = Color::from_rgb(0.3 + pulse * 0.4, 0.5 + pulse * 0.3, 0.85 + pulse * 0.15);

        container(
            column![
                icon_to_text(Bootstrap::ArrowClockwise)
                    .size(32.0)
                    .style(iced::theme::Text::Color(icon_color)),
                Space::with_height(8),
                text("Scanning...")
                    .size(12)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y()
        .into()
    } else if projects_state.projects_dir.is_none() {
        container(
            column![
                icon_to_text(Bootstrap::FolderPlus)
                    .size(36.0)
                    .style(iced::theme::Text::Color(colors.cosmic_accent)),
                Space::with_height(12),
                text("Select Directory")
                    .size(13)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y()
        .into()
    } else {
        let filtered = projects_state.filtered_projects();

        if filtered.is_empty() {
            container(
                column![
                    icon_to_text(Bootstrap::FolderX)
                        .size(32.0)
                        .style(iced::theme::Text::Color(colors.warning)),
                    Space::with_height(8),
                    text("No projects")
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
        } else {
            let mut projects_column = Column::new().spacing(4).width(Length::Fill);

            for (display_idx, (actual_idx, project)) in filtered.iter().enumerate() {
                let is_selected = projects_state.selected_project_index == Some(*actual_idx);
                let type_color = project.project_type.color();

                let project_item = button(
                    row![
                        container(
                            text(project.project_type.short_name())
                                .size(10)
                                .style(iced::theme::Text::Color(Color::WHITE))
                        )
                        .width(Length::Fixed(24.0))
                        .height(Length::Fixed(22.0))
                        .center_x()
                        .center_y()
                        .style(iced::theme::Container::Custom(Box::new(TypeBadgeStyle {
                            color: Color::from_rgb(type_color.0, type_color.1, type_color.2),
                        }))),
                        Space::with_width(10),
                        column![
                            text(&project.name)
                                .size(14)
                                .style(iced::theme::Text::Color(if is_selected {
                                    colors.cosmic_accent
                                } else {
                                    colors.text_primary
                                })),
                            text(project.project_type.display_name())
                                .size(11)
                                .style(iced::theme::Text::Color(colors.text_disabled)),
                        ]
                        .spacing(1)
                        .width(Length::Fill),
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center)
                    .width(Length::Fill),
                )
                .style(iced::theme::Button::Custom(Box::new(ProjectButtonStyle {
                    mode: theme_mode,
                    is_selected,
                })))
                .on_press(Message::ProjectSelected(display_idx))
                .width(Length::Fill)
                .padding([8, 10]);

                projects_column = projects_column.push(project_item);
            }

            scrollable(
                container(projects_column)
                    .width(Length::Fill)
                    .padding([4, 16, 4, 4]),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }
    };

    // Status bar
    let status_text = if let Some(dir) = &projects_state.projects_dir {
        let dir_name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("...");
        format!("{} • {} projects", dir_name, projects_state.known_projects_count())
    } else {
        "No directory selected".to_string()
    };

    container(
        column![
            row![
                text("Projects")
                    .size(16)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                Space::with_width(Length::Fill),
                dir_row,
            ]
            .spacing(0)
            .align_items(Alignment::Center)
            .width(Length::Fill),
            Space::with_height(10),
            search_bar,
            Space::with_height(10),
            container(projects_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(iced::theme::Container::Custom(Box::new(ItemStyle {
                    mode: theme_mode
                }))),
            Space::with_height(8),
            text(&status_text)
                .size(10)
                .style(iced::theme::Text::Color(colors.text_disabled)),
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding([12, 14])
    .style(iced::theme::Container::Custom(Box::new(CardStyle {
        mode: theme_mode,
    })))
    .into()
}

fn build_project_actions_panel<'a>(
    state: &'a AppState,
    theme_mode: ThemeMode,
    terminal_content: &'a text_editor::Content,
) -> Element<'a, Message> {
    let colors = get_colors(theme_mode);
    let projects_state = &state.projects_state;

    let content: Element<Message> = if let Some(project) = projects_state.selected_project() {
        // Project info header
        let type_color = project.project_type.color();
        let project_header = row![
            container(
                text(project.project_type.short_name())
                .size(14)
                .style(iced::theme::Text::Color(Color::WHITE))
            )
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .center_x()
            .center_y()
            .style(iced::theme::Container::Custom(Box::new(TypeBadgeStyle {
                color: Color::from_rgb(type_color.0, type_color.1, type_color.2),
            }))),
            Space::with_width(12),
            column![
                text(&project.name)
                    .size(18)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                row![
                    text(project.project_type.display_name())
                        .size(11)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                    text(if let Some(pm) = project.package_manager {
                        format!(" ({}) • ", pm.display_name())
                    } else {
                        " • ".to_string()
                    })
                        .size(11)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                    text(project.path.to_string_lossy().to_string())
                        .size(11)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                ]
                .spacing(0),
            ]
            .spacing(3),
            Space::with_width(Length::Fill),
            button(
                icon_to_text(Bootstrap::Terminal)
                    .size(14.0)
                    .style(iced::theme::Text::Color(colors.text_secondary))
            )
            .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
                mode: theme_mode
            })))
            .on_press(Message::OpenProjectInTerminal(
                projects_state.selected_project_index.unwrap_or(0)
            ))
            .padding([6, 10]),
            Space::with_width(6),
            button(
                icon_to_text(Bootstrap::CodeSquare)
                    .size(14.0)
                    .style(iced::theme::Text::Color(colors.text_secondary))
            )
            .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
                mode: theme_mode
            })))
            .on_press(Message::OpenProjectInEditor(
                projects_state.selected_project_index.unwrap_or(0)
            ))
            .padding([6, 10]),
        ]
        .spacing(0)
        .align_items(Alignment::Center)
        .width(Length::Fill);

        // Command buttons
        let commands = project.get_commands();
        let mut cmd_buttons = Row::new().spacing(8);

        for cmd in commands.iter().take(5) {
            let cmd_clone = cmd.clone();
            let is_running = projects_state.terminal_output.is_running;

            cmd_buttons = cmd_buttons.push(
                button(
                    text(&cmd.name)
                        .size(13)
                        .horizontal_alignment(iced::alignment::Horizontal::Center),
                )
                .style(iced::theme::Button::Custom(Box::new(CommandButtonStyle {
                    mode: theme_mode,
                })))
                .on_press_maybe(if is_running {
                    None
                } else {
                    Some(Message::RunCommand(cmd_clone))
                })
                .padding([8, 14])
                .width(Length::Fill),
            );
        }

        // Terminal output area with running indicator
        let is_running = projects_state.terminal_output.is_running;
        let terminal_header = row![
            icon_to_text(if is_running { Bootstrap::CircleFill } else { Bootstrap::Terminal })
                .size(12.0)
                .style(iced::theme::Text::Color(if is_running {
                    colors.success
                } else {
                    colors.text_secondary
                })),
            Space::with_width(8),
            text(if is_running { "Running..." } else { "Output" })
                .size(12)
                .style(iced::theme::Text::Color(if is_running {
                    colors.success
                } else {
                    colors.text_secondary
                })),
            Space::with_width(Length::Fill),
            button(
                row![
                    icon_to_text(if projects_state.terminal_output.copy_feedback {
                        Bootstrap::CheckLg
                    } else {
                        Bootstrap::Clipboard
                    })
                        .size(11.0)
                        .style(iced::theme::Text::Color(if projects_state.terminal_output.copy_feedback {
                            colors.success
                        } else {
                            colors.text_secondary
                        })),
                    Space::with_width(4),
                    text(if projects_state.terminal_output.copy_feedback { "Copied!" } else { "Copy" })
                        .size(11)
                        .style(iced::theme::Text::Color(if projects_state.terminal_output.copy_feedback {
                            colors.success
                        } else {
                            colors.text_primary
                        })),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
                mode: theme_mode,
            })))
            .on_press_maybe(if !projects_state.terminal_output.lines.is_empty() && !projects_state.terminal_output.copy_feedback {
                Some(Message::CopyTerminalOutput)
            } else {
                None
            })
            .padding([4, 8]),
            Space::with_width(6),
            if is_running {
                button(
                    row![
                        icon_to_text(Bootstrap::StopFill)
                            .size(11.0)
                            .style(iced::theme::Text::Color(Color::WHITE)),
                        Space::with_width(4),
                        text("Stop").size(11),
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center),
                )
                .style(iced::theme::Button::Custom(Box::new(StopButtonStyle { mode: theme_mode, is_active: true })))
                .on_press(Message::StopCommand)
                .padding([4, 10])
            } else {
                button(
                    text("Clear").size(11),
                )
                .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle { mode: theme_mode })))
                .on_press_maybe(if !projects_state.terminal_output.lines.is_empty() {
                    Some(Message::ClearTerminal)
                } else {
                    None
                })
                .padding([4, 8])
            },
        ]
        .spacing(0)
        .align_items(Alignment::Center)
        .width(Length::Fill);

        let terminal_font = Font::with_name("JetBrains Mono");

        let terminal_view: Element<Message> = if projects_state.terminal_output.lines.is_empty() {
            container(
                column![
                    icon_to_text(Bootstrap::Terminal)
                        .size(28.0)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                    Space::with_height(8),
                    text("Run a command to see output")
                        .size(11)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
        } else {
            // Use text_editor for selectable/copyable terminal output, wrapped in scrollable
            scrollable(
                text_editor(terminal_content)
                    .font(terminal_font)
                    .on_action(Message::TerminalEditorAction)
                    .style(iced::theme::TextEditor::Custom(Box::new(TerminalEditorStyle {
                        mode: theme_mode,
                    })))
            )
            .id(scrollable::Id::new("terminal_scroll"))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        column![
            project_header,
            Space::with_height(12),
            cmd_buttons,
            Space::with_height(12),
            terminal_header,
            Space::with_height(8),
            container(terminal_view)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(iced::theme::Container::Custom(Box::new(TerminalStyle {
                    mode: theme_mode,
                }))),
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        // No project selected
        container(
            column![
                icon_to_text(Bootstrap::ArrowLeft)
                    .size(40.0)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
                Space::with_height(16),
                text("Select a project")
                    .size(14)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_height(4),
                text("Choose a project from the list to see actions")
                    .size(12)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y()
        .into()
    };

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([12, 14])
        .style(iced::theme::Container::Custom(Box::new(CardStyle {
            mode: theme_mode,
        })))
        .into()
}

// ============== DOCKER TAB ==============

// Helper function to build info rows
fn build_info_row<'a>(label: &str, value: &str, value_color: Color, is_mono: bool, _theme_mode: ThemeMode) -> Element<'a, Message> {
    let colors = get_colors(_theme_mode);
    let value_text = if is_mono {
        text(value)
            .size(12)
            .font(Font::with_name("JetBrains Mono"))
            .style(iced::theme::Text::Color(value_color))
    } else {
        text(value)
            .size(12)
            .style(iced::theme::Text::Color(value_color))
    };
    
    row![
        text(label)
            .size(11)
            .width(Length::Fixed(75.0))
            .style(iced::theme::Text::Color(colors.text_disabled)),
        value_text,
    ]
    .spacing(8)
    .align_items(Alignment::Center)
    .into()
}

// Helper to build collapsible sections
fn build_section<'a>(title: &str, content: Element<'a, Message>, theme_mode: ThemeMode, colors: crate::theme::ColorScheme) -> Element<'a, Message> {
    column![
        row![
            container(Space::new(Length::Fixed(3.0), Length::Fixed(14.0)))
                .style(iced::theme::Container::Custom(Box::new(AccentBarStyle { mode: theme_mode }))),
            Space::with_width(8),
            text(title)
                .size(13)
                .style(iced::theme::Text::Color(colors.text_secondary)),
        ]
        .spacing(0)
        .align_items(Alignment::Center),
        Space::with_height(8),
        container(content)
            .padding([10, 10, 10, 12])
            .style(iced::theme::Container::Custom(Box::new(SectionStyle { mode: theme_mode })))
            .width(Length::Fill),
    ]
    .spacing(0)
    .width(Length::Fill)
    .into()
}

fn build_docker_tab<'a>(state: &'a AppState, theme_mode: ThemeMode, docker_logs_content: &'a text_editor::Content) -> Element<'a, Message> {
    let colors = get_colors(theme_mode);
    let docker_state = &state.docker_state;

    // Left panel - Container list
    let left_panel = build_docker_containers_panel(state, theme_mode);

    // Right panel - Container actions and logs
    let right_panel = build_docker_actions_panel(state, theme_mode, docker_logs_content);

    // Main layout with two panels
    let main_content: Element<Message> = row![
        container(left_panel)
            .width(Length::FillPortion(2))
            .height(Length::Fill),
        Space::with_width(12),
        container(right_panel)
            .width(Length::FillPortion(3))
            .height(Length::Fill),
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into();

    // Check if there's a confirmation dialog to show
    if let Some(ref action) = docker_state.confirm_action {
        let running_count = docker_state.containers.iter()
            .filter(|c| c.status.contains("Up"))
            .count();
        let stop_all_desc = format!("Stop all {} running container(s)", running_count);
        
        let (title, command, description): (&str, &str, &str) = match action.as_str() {
            "images" => (
                "Prune Images?",
                "docker image prune -f",
                "This will remove all dangling images"
            ),
            "volumes" => (
                "Prune Volumes?",
                "docker volume prune -f",
                "This will remove all unused volumes"
            ),
            "all" => (
                "Prune All?",
                "docker system prune -a -f --volumes",
                "This will remove ALL unused data"
            ),
            "stop_all" => (
                "Stop All?",
                "docker stop $(docker ps -q)",
                &stop_all_desc
            ),
            _ => ("Confirm?", "", ""),
        };

        // Modal dialog content - wider
        let modal_content = container(
            column![
                text(title)
                    .size(18)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                Space::with_height(12),
                text(description)
                    .size(13)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_height(16),
                container(
                    text(command)
                        .size(11)
                        .font(Font::with_name("JetBrains Mono"))
                        .style(iced::theme::Text::Color(Color::from_rgb(0.9, 0.75, 0.4)))
                )
                .padding([10, 16])
                .width(Length::Fill)
                .style(iced::theme::Container::Custom(Box::new(TerminalStyle { mode: theme_mode }))),
                Space::with_height(20),
                row![
                    button(
                        text("Cancel").size(13)
                    )
                    .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
                        mode: theme_mode,
                    })))
                    .on_press(Message::DockerCancelConfirm)
                    .padding([10, 24]),
                    Space::with_width(16),
                    button(
                        text("Execute").size(13)
                    )
                    .style(iced::theme::Button::Custom(Box::new(DangerButtonStyle {
                        mode: theme_mode,
                    })))
                    .on_press(Message::DockerExecuteConfirmed)
                    .padding([10, 24]),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            ]
            .spacing(0)
            .align_items(Alignment::Center)
            .padding(28)
            .width(Length::Fixed(420.0)),
        )
        .style(iced::theme::Container::Custom(Box::new(ModalDialogStyle { mode: theme_mode })));

        // Use iced_aw modal
        modal(main_content, Some(modal_content))
            .backdrop(Message::DockerCancelConfirm)
            .on_esc(Message::DockerCancelConfirm)
            .into()
    } else {
        main_content
    }
}

fn build_docker_containers_panel(state: &AppState, theme_mode: ThemeMode) -> Element<'_, Message> {
    let colors = get_colors(theme_mode);
    let docker_state = &state.docker_state;

    // Refresh button
    let refresh_button = button(
        icon_to_text(Bootstrap::ArrowClockwise)
            .size(14.0)
            .style(iced::theme::Text::Color(colors.text_primary))
    )
    .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
        mode: theme_mode
    })))
    .on_press(Message::DockerRefresh)
    .padding([8, 10]);

    // Search bar
    let search_bar = text_input("Search containers...", &docker_state.search_query)
        .on_input(Message::DockerContainerSearchChanged)
        .width(Length::Fill)
        .size(14)
        .padding(10)
        .style(iced::theme::TextInput::Custom(Box::new(TextInputStyle {
            mode: theme_mode,
        })));

    // Containers list
    let containers_content: Element<Message> = if docker_state.loading {
        let pulse = ((state.loading_rotation * 3.0).sin() + 1.0) / 2.0;
        let icon_color = Color::from_rgb(0.3 + pulse * 0.4, 0.5 + pulse * 0.3, 0.85 + pulse * 0.15);

        container(
            column![
                icon_to_text(Bootstrap::ArrowClockwise)
                    .size(32.0)
                    .style(iced::theme::Text::Color(icon_color)),
                Space::with_height(8),
                text("Loading containers...")
                    .size(12)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y()
        .into()
    } else {
        let filtered = docker_state.filtered_containers();

        if filtered.is_empty() {
            container(
                column![
                    icon_to_text(Bootstrap::Box)
                        .size(32.0)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                    Space::with_height(8),
                    text(if docker_state.search_query.is_empty() {
                        "No containers"
                    } else {
                        "No matching containers"
                    })
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
        } else {
            let mut containers_column = Column::new().spacing(4).width(Length::Fill);

            for cont in filtered {
                let is_selected = docker_state.selected_container_id.as_ref()
                    .map(|id| id == &cont.id)
                    .unwrap_or(false);

                let is_running = cont.status.contains("Up");

                // Status color
                let status_color = if is_running {
                    colors.success
                } else if cont.status.contains("Exited") {
                    colors.warning
                } else {
                    colors.text_disabled
                };

                // Action buttons for quick actions - clean and minimal
                let mut action_row = Row::new().spacing(2).align_items(Alignment::Center);

                // Start/Stop button based on state
                if is_running {
                    // Stop button for running containers
                    let id = cont.id.clone();
                    action_row = action_row.push(
                        button(
                            icon_to_text(Bootstrap::StopFill)
                                .size(12.0)
                                .style(iced::theme::Text::Color(colors.warning))
                        )
                        .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle { 
                            mode: theme_mode,
                        })))
                        .on_press(Message::DockerContainerStop(id))
                        .padding([6, 7])
                    );
                } else {
                    // Start button for stopped containers
                    let id = cont.id.clone();
                    action_row = action_row.push(
                        button(
                            icon_to_text(Bootstrap::PlayFill)
                                .size(12.0)
                                .style(iced::theme::Text::Color(colors.success))
                        )
                        .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle { 
                            mode: theme_mode,
                        })))
                        .on_press(Message::DockerContainerStart(id))
                        .padding([6, 7])
                    );
                }

                // Restart button
                let id = cont.id.clone();
                action_row = action_row.push(
                    button(
                        icon_to_text(Bootstrap::ArrowClockwise)
                            .size(12.0)
                            .style(iced::theme::Text::Color(colors.cosmic_accent))
                    )
                    .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle { 
                        mode: theme_mode,
                    })))
                    .on_press(Message::DockerContainerRestart(id))
                    .padding([6, 7])
                );

                // Delete button
                let id = cont.id.clone();
                action_row = action_row.push(
                    button(
                        icon_to_text(Bootstrap::Trash)
                            .size(12.0)
                            .style(iced::theme::Text::Color(Color::from_rgb(0.9, 0.35, 0.35)))
                    )
                    .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle { 
                        mode: theme_mode,
                    })))
                    .on_press(Message::DockerContainerDelete(id))
                    .padding([6, 7])
                );

                // Truncate image name for display
                let image_display = if cont.image.len() > 30 {
                    format!("{}...", &cont.image[..27])
                } else {
                    cont.image.clone()
                };

                let container_item = button(
                    row![
                        iced::widget::container(
                            icon_to_text(if is_running { Bootstrap::CircleFill } else { Bootstrap::Circle })
                                .size(10.0)
                                .style(iced::theme::Text::Color(status_color))
                        )
                        .width(Length::Fixed(20.0))
                        .height(Length::Fixed(20.0))
                        .center_x()
                        .center_y(),
                        Space::with_width(8),
                        column![
                            text(&cont.name)
                                .size(14)
                                .style(iced::theme::Text::Color(if is_selected {
                                    colors.cosmic_accent
                                } else {
                                    colors.text_primary
                                })),
                            text(&image_display)
                                .size(11)
                                .style(iced::theme::Text::Color(colors.text_disabled)),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        Space::with_width(8),
                        action_row,
                        Space::with_width(8),
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center)
                    .width(Length::Fill),
                )
                .style(iced::theme::Button::Custom(Box::new(ProjectButtonStyle {
                    mode: theme_mode,
                    is_selected,
                })))
                .on_press(Message::DockerContainerSelected(Some(cont.id.clone())))
                .width(Length::Fill)
                .padding([8, 6]);

                containers_column = containers_column.push(container_item);
            }

            scrollable(
                container(containers_column)
                    .width(Length::Fill)
                    .padding([4, 16, 4, 4]),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }
    };

    // Status bar
    let running_count = docker_state.containers.iter().filter(|c| c.status.contains("Up")).count();
    let status_text = format!("{} running / {} total", running_count, docker_state.containers.len());

    container(
        column![
            row![
                text("Containers")
                    .size(18)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                Space::with_width(Length::Fill),
                refresh_button,
            ]
            .spacing(0)
            .align_items(Alignment::Center)
            .width(Length::Fill),
            Space::with_height(10),
            search_bar,
            Space::with_height(10),
            container(containers_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(iced::theme::Container::Custom(Box::new(ItemStyle {
                    mode: theme_mode
                }))),
            Space::with_height(8),
            text(&status_text)
                .size(12)
                .style(iced::theme::Text::Color(colors.text_disabled)),
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding([12, 14])
    .style(iced::theme::Container::Custom(Box::new(CardStyle {
        mode: theme_mode,
    })))
    .into()
}

fn build_docker_actions_panel<'a>(state: &'a AppState, theme_mode: ThemeMode, docker_logs_content: &'a text_editor::Content) -> Element<'a, Message> {
    let colors = get_colors(theme_mode);
    let docker_state = &state.docker_state;

    let content: Element<Message> = if let Some(cont) = docker_state.selected_container() {
        let is_running = cont.status.contains("Up");
        
        // Container info header
        let status_color = if is_running {
            colors.success
        } else if cont.status.contains("Exited") {
            colors.warning
        } else {
            colors.text_disabled
        };

        // Back button
        let back_button = button(
            row![
                icon_to_text(Bootstrap::ArrowLeft)
                    .size(12.0)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_width(4),
                text("Back").size(12).style(iced::theme::Text::Color(colors.text_secondary))
            ]
            .spacing(0)
            .align_items(Alignment::Center)
        )
        .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
            mode: theme_mode,
        })))
        .on_press(Message::DockerContainerSelected(None))
        .padding([6, 10]);

        // Refresh logs button
        let refresh_logs_btn = button(
            icon_to_text(Bootstrap::ArrowClockwise)
                .size(12.0)
                .style(iced::theme::Text::Color(colors.text_secondary))
        )
        .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
            mode: theme_mode,
        })))
        .on_press(Message::DockerContainerSelected(Some(cont.id.clone())))
        .padding([6, 8]);

        // Container ID (short)
        let short_id = if cont.id.len() > 12 { &cont.id[..12] } else { &cont.id };
        
        // Ports display
        let ports_display = if cont.ports.is_empty() {
            "No ports".to_string()
        } else {
            // Simplify ports display
            let ports: Vec<&str> = cont.ports.split(',').take(2).collect();
            if cont.ports.split(',').count() > 2 {
                format!("{}, +{} more", ports.join(", "), cont.ports.split(',').count() - 2)
            } else {
                ports.join(", ")
            }
        };

        let container_header = column![
            row![
                iced::widget::container(
                    icon_to_text(if is_running { Bootstrap::CircleFill } else { Bootstrap::Circle })
                        .size(14.0)
                        .style(iced::theme::Text::Color(status_color))
                )
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .center_x()
                .center_y(),
                Space::with_width(10),
                column![
                    text(&cont.name)
                        .size(16)
                        .style(iced::theme::Text::Color(colors.text_primary)),
                    text(&cont.image)
                        .size(11)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                back_button,
            ]
            .spacing(0)
            .align_items(Alignment::Center)
            .width(Length::Fill),
            Space::with_height(8),
            row![
                // Status badge
                iced::widget::container(
                    text(if is_running { "Running" } else { "Stopped" })
                        .size(10)
                        .style(iced::theme::Text::Color(Color::WHITE))
                )
                .padding([3, 8])
                .style(iced::theme::Container::Custom(Box::new(StatusBadgeStyle {
                    color: status_color,
                }))),
                Space::with_width(8),
                // ID
                text(format!("ID: {}", short_id))
                    .size(10)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
                Space::with_width(12),
                // Ports
                icon_to_text(Bootstrap::Ethernet)
                    .size(10.0)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
                Space::with_width(4),
                text(&ports_display)
                    .size(10)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        ]
        .spacing(0)
        .width(Length::Fill);

        // Action buttons - compact row
        let mut action_buttons = Row::new().spacing(6);

        // Start/Stop button based on state
        if is_running {
            action_buttons = action_buttons.push(
                button(
                    icon_to_text(Bootstrap::StopFill)
                        .size(12.0)
                        .style(iced::theme::Text::Color(colors.warning))
                )
                .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerContainerStop(cont.id.clone()))
                .padding([6, 8]),
            );
        } else {
            action_buttons = action_buttons.push(
                button(
                    icon_to_text(Bootstrap::PlayFill)
                        .size(12.0)
                        .style(iced::theme::Text::Color(colors.success))
                )
                .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerContainerStart(cont.id.clone()))
                .padding([6, 8]),
            );
        }

        // Restart button
        action_buttons = action_buttons.push(
            button(
                icon_to_text(Bootstrap::ArrowClockwise)
                    .size(12.0)
                    .style(iced::theme::Text::Color(colors.cosmic_accent))
            )
            .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                mode: theme_mode,
            })))
            .on_press(Message::DockerContainerRestart(cont.id.clone()))
            .padding([6, 8]),
        );

        // Info button
        action_buttons = action_buttons.push(
            button(
                icon_to_text(Bootstrap::InfoCircle)
                    .size(12.0)
                    .style(iced::theme::Text::Color(colors.text_secondary))
            )
            .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                mode: theme_mode,
            })))
            .on_press(Message::DockerShowContainerInfo(cont.id.clone()))
            .padding([6, 8]),
        );

        // Exec button - only enabled for running containers
        action_buttons = action_buttons.push(
            button(
                icon_to_text(Bootstrap::Terminal)
                    .size(12.0)
                    .style(iced::theme::Text::Color(if is_running { colors.text_secondary } else { colors.text_disabled }))
            )
            .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                mode: theme_mode,
            })))
            .on_press_maybe(if is_running {
                Some(Message::DockerExecIntoContainer(cont.id.clone()))
            } else {
                None
            })
            .padding([6, 8]),
        );

        // Delete button
        action_buttons = action_buttons.push(
            button(
                icon_to_text(Bootstrap::Trash)
                    .size(12.0)
                    .style(iced::theme::Text::Color(Color::from_rgb(0.9, 0.35, 0.35)))
            )
            .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                mode: theme_mode,
            })))
            .on_press(Message::DockerContainerDelete(cont.id.clone()))
            .padding([6, 8]),
        );

        // Copy button
        let copy_btn = button(
            row![
                icon_to_text(if docker_state.copy_feedback {
                    Bootstrap::CheckLg
                } else {
                    Bootstrap::Clipboard
                })
                    .size(11.0)
                    .style(iced::theme::Text::Color(if docker_state.copy_feedback {
                        colors.success
                    } else {
                        colors.text_secondary
                    })),
                Space::with_width(4),
                text(if docker_state.copy_feedback { "Copied!" } else { "Copy" })
                    .size(11)
                    .style(iced::theme::Text::Color(if docker_state.copy_feedback {
                        colors.success
                    } else {
                        colors.text_secondary
                    })),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
            mode: theme_mode,
        })))
        .on_press_maybe(if !docker_state.logs.is_empty() && !docker_state.copy_feedback {
            Some(Message::DockerCopyLogs)
        } else {
            None
        })
        .padding([4, 8]);

        // Logs header
        let logs_header = row![
            icon_to_text(Bootstrap::Terminal)
                .size(14.0)
                .style(iced::theme::Text::Color(colors.text_secondary)),
            Space::with_width(8),
            text("Logs")
                .size(14)
                .style(iced::theme::Text::Color(colors.text_secondary)),
            Space::with_width(Length::Fill),
            copy_btn,
            Space::with_width(6),
            refresh_logs_btn,
        ]
        .spacing(0)
        .align_items(Alignment::Center)
        .width(Length::Fill);

        // Logs content with text editor for selection
        let terminal_font = Font::with_name("JetBrains Mono");
        let logs_content: Element<Message> = if docker_state.logs.is_empty() {
            iced::widget::container(
                column![
                    icon_to_text(Bootstrap::Terminal)
                        .size(28.0)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                    Space::with_height(8),
                    text("No logs")
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_disabled)),
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
        } else {
            // Use text_editor for selectable/copyable logs with scrollable
            scrollable(
                text_editor(docker_logs_content)
                    .font(terminal_font)
                    .on_action(Message::DockerLogsEditorAction)
                    .style(iced::theme::TextEditor::Custom(Box::new(TerminalEditorStyle {
                        mode: theme_mode,
                    })))
            )
            .id(scrollable::Id::new("docker_logs_scroll"))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        // Show info panel or logs
        let content_panel: Element<Message> = if docker_state.show_info {
            let info_header = row![
                icon_to_text(Bootstrap::InfoCircle)
                    .size(14.0)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_width(8),
                text("Container Info")
                    .size(14)
                    .style(iced::theme::Text::Color(colors.text_secondary)),
                Space::with_width(Length::Fill),
                if docker_state.copy_feedback {
                    container(
                        row![
                            icon_to_text(Bootstrap::CheckLg)
                                .size(11.0)
                                .style(iced::theme::Text::Color(colors.success)),
                            Space::with_width(4),
                            text("Copied!").size(11).style(iced::theme::Text::Color(colors.success)),
                        ]
                        .spacing(0)
                        .align_items(Alignment::Center)
                    )
                    .padding([4, 8])
                } else {
                    container(Space::new(Length::Shrink, Length::Shrink))
                },
                Space::with_width(8),
                button(
                    row![
                        icon_to_text(Bootstrap::Terminal)
                            .size(11.0)
                            .style(iced::theme::Text::Color(colors.text_secondary)),
                        Space::with_width(4),
                        text("Logs").size(12).style(iced::theme::Text::Color(colors.text_secondary))
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center)
                )
                .style(iced::theme::Button::Custom(Box::new(SecondaryButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerContainerSelected(Some(cont.id.clone())))
                .padding([6, 10]),
            ]
            .spacing(0)
            .align_items(Alignment::Center)
            .width(Length::Fill);

            let info_content: Element<Message> = if docker_state.info_loading {
                iced::widget::container(
                    column![
                        icon_to_text(Bootstrap::ArrowClockwise)
                            .size(24.0)
                            .style(iced::theme::Text::Color(colors.text_disabled)),
                        Space::with_height(8),
                        text("Loading container info...").size(12).style(iced::theme::Text::Color(colors.text_disabled)),
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center)
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x()
                .center_y()
                .into()
            } else if let Some(ref info) = docker_state.container_info {
                // Stats section (if running)
                let stats_section: Element<Message> = if is_running {
                    if let Some((cpu, mem, net)) = &docker_state.container_stats {
                        container(
                            row![
                                // CPU
                                column![
                                    text("CPU")
                                        .size(11)
                                        .style(iced::theme::Text::Color(colors.text_disabled)),
                                    text(cpu)
                                        .size(16)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.cosmic_accent)),
                                ]
                                .spacing(3)
                                .align_items(Alignment::Center)
                                .width(Length::Fill),
                                // Memory
                                column![
                                    text("Memory")
                                        .size(11)
                                        .style(iced::theme::Text::Color(colors.text_disabled)),
                                    text(mem)
                                        .size(14)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.success)),
                                ]
                                .spacing(3)
                                .align_items(Alignment::Center)
                                .width(Length::Fill),
                                // Network
                                column![
                                    text("Network I/O")
                                        .size(11)
                                        .style(iced::theme::Text::Color(colors.text_disabled)),
                                    text(net)
                                        .size(13)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.text_secondary)),
                                ]
                                .spacing(3)
                                .align_items(Alignment::Center)
                                .width(Length::Fill),
                                // Refresh button
                                button(
                                    icon_to_text(Bootstrap::ArrowClockwise)
                                        .size(12.0)
                                        .style(iced::theme::Text::Color(colors.text_secondary))
                                )
                                .style(iced::theme::Button::Custom(Box::new(IconActionButtonStyle {
                                    mode: theme_mode,
                                })))
                                .on_press(Message::DockerRefreshStats(cont.id.clone()))
                                .padding([4, 6]),
                            ]
                            .spacing(8)
                            .align_items(Alignment::Center)
                            .padding([12, 16])
                        )
                        .style(iced::theme::Container::Custom(Box::new(StatsContainerStyle { mode: theme_mode })))
                        .width(Length::Fill)
                        .into()
                    } else {
                        container(
                            text("Loading stats...")
                                .size(11)
                                .style(iced::theme::Text::Color(colors.text_disabled))
                        )
                        .padding([8, 12])
                        .into()
                    }
                } else {
                    container(Space::new(Length::Shrink, Length::Shrink)).into()
                };

                // General info section
                let general_info = container(
                    column![
                        build_info_row("ID", &cont.id, colors.text_secondary, true, theme_mode),
                        build_info_row("Image", &cont.image, colors.text_secondary, true, theme_mode),
                        build_info_row("Status", &cont.status, if is_running { colors.success } else { colors.warning }, false, theme_mode),
                        build_info_row("Ports", if cont.ports.is_empty() { "None" } else { &cont.ports }, colors.text_secondary, true, theme_mode),
                        build_info_row("Created", &cont.created, colors.text_secondary, false, theme_mode),
                        build_info_row("Restart", &info.restart_policy, colors.text_secondary, false, theme_mode),
                        if !info.working_dir.is_empty() {
                            build_info_row("Workdir", &info.working_dir, colors.text_secondary, true, theme_mode)
                        } else {
                            Space::new(Length::Shrink, Length::Shrink).into()
                        },
                        if !info.user.is_empty() {
                            build_info_row("User", &info.user, colors.text_secondary, false, theme_mode)
                        } else {
                            Space::new(Length::Shrink, Length::Shrink).into()
                        },
                    ]
                    .spacing(5)
                    .width(Length::Fill)
                )
                .padding([10, 12])
                .width(Length::Fill);

                // Networks section
                let networks_section: Element<Message> = if !info.networks.is_empty() {
                    let mut net_col = Column::new().spacing(3);
                    for (name, ip) in &info.networks {
                        net_col = net_col.push(
                            row![
                                text(name)
                                    .size(12)
                                    .style(iced::theme::Text::Color(colors.cosmic_accent)),
                                Space::with_width(8),
                                text(if ip.is_empty() { "No IP" } else { ip })
                                    .size(12)
                                    .font(Font::with_name("JetBrains Mono"))
                                    .style(iced::theme::Text::Color(colors.text_secondary)),
                            ]
                            .spacing(0)
                            .align_items(Alignment::Center)
                        );
                    }
                    build_section("Networks", net_col.into(), theme_mode, colors)
                } else {
                    Space::new(Length::Shrink, Length::Shrink).into()
                };

                // Mounts section
                let mounts_section: Element<Message> = if !info.mounts.is_empty() {
                    let mut mounts_col = Column::new().spacing(4);
                    for (mount_type, source, dest) in &info.mounts {
                        let source_display = if source.len() > 30 { format!("...{}", &source[source.len()-27..]) } else { source.clone() };
                        mounts_col = mounts_col.push(
                            row![
                                container(
                                    text(mount_type)
                                        .size(9)
                                        .style(iced::theme::Text::Color(colors.text_disabled))
                                )
                                .padding([2, 5])
                                .style(iced::theme::Container::Custom(Box::new(TagStyle { mode: theme_mode }))),
                                Space::with_width(6),
                                text(&source_display)
                                    .size(11)
                                    .font(Font::with_name("JetBrains Mono"))
                                    .style(iced::theme::Text::Color(colors.text_disabled)),
                                Space::with_width(4),
                                text("→")
                                    .size(11)
                                    .style(iced::theme::Text::Color(colors.text_disabled)),
                                Space::with_width(4),
                                text(dest)
                                    .size(11)
                                    .font(Font::with_name("JetBrains Mono"))
                                    .style(iced::theme::Text::Color(colors.text_secondary)),
                            ]
                            .spacing(0)
                            .align_items(Alignment::Center)
                        );
                    }
                    build_section("Mounts", mounts_col.into(), theme_mode, colors)
                } else {
                    Space::new(Length::Shrink, Length::Shrink).into()
                };

                // Environment variables section
                let env_section: Element<Message> = if !info.env_vars.is_empty() {
                    let mut env_col = Column::new().spacing(2);
                    for (key, value) in &info.env_vars {
                        let key_clone = key.clone();
                        let value_clone = value.clone();
                        let display_value = if value.len() > 35 { format!("{}...", &value[..32]) } else { value.clone() };
                        
                        env_col = env_col.push(
                            button(
                                row![
                                    text(key)
                                        .size(11)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.cosmic_accent)),
                                    text("=")
                                        .size(11)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.text_disabled)),
                                    text(&display_value)
                                        .size(11)
                                        .font(Font::with_name("JetBrains Mono"))
                                        .style(iced::theme::Text::Color(colors.text_secondary)),
                                ]
                                .spacing(0)
                                .align_items(Alignment::Center)
                            )
                            .style(iced::theme::Button::Custom(Box::new(EnvVarRowStyle {
                                mode: theme_mode,
                            })))
                            .on_press(Message::DockerCopyEnvVar(key_clone, value_clone))
                            .padding([4, 6])
                            .width(Length::Fill)
                        );
                    }
                    build_section(&format!("Environment ({})", info.env_vars.len()), env_col.into(), theme_mode, colors)
                } else {
                    Space::new(Length::Shrink, Length::Shrink).into()
                };

                scrollable(
                    column![
                        stats_section,
                        Space::with_height(12),
                        general_info,
                        Space::with_height(12),
                        networks_section,
                        Space::with_height(8),
                        mounts_section,
                        Space::with_height(8),
                        env_section,
                        Space::with_height(16),
                    ]
                    .spacing(0)
                    .width(Length::Fill)
                    .padding([0, 18, 0, 0]) // Right padding for scrollbar
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            } else {
                iced::widget::container(
                    text("Failed to load container info").size(12).style(iced::theme::Text::Color(colors.text_disabled))
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x()
                .center_y()
                .into()
            };

            column![
                info_header,
                Space::with_height(8),
                iced::widget::container(info_content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(iced::theme::Container::Custom(Box::new(ItemStyle {
                        mode: theme_mode,
                    }))),
            ]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            column![
                logs_header,
                Space::with_height(8),
                iced::widget::container(logs_content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(8)
                    .style(iced::theme::Container::Custom(Box::new(TerminalStyle {
                        mode: theme_mode,
                    }))),
            ]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        column![
            container_header,
            Space::with_height(8),
            action_buttons,
            Space::with_height(12),
            content_panel,
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        // No container selected - show overview with stats and prune options
        let running_count = docker_state.containers.iter()
            .filter(|c| c.status.contains("Up"))
            .count();
        let stopped_count = docker_state.containers.len() - running_count;

        // Stats row
        let stats_row = row![
            iced::widget::container(
                column![
                    text(format!("{}", running_count))
                        .size(32)
                        .style(iced::theme::Text::Color(colors.success)),
                    text("Running")
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(2)
                .align_items(Alignment::Center)
            )
            .padding([16, 28])
            .style(iced::theme::Container::Custom(Box::new(ItemStyle { mode: theme_mode }))),
            Space::with_width(12),
            iced::widget::container(
                column![
                    text(format!("{}", stopped_count))
                        .size(32)
                        .style(iced::theme::Text::Color(colors.warning)),
                    text("Stopped")
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(2)
                .align_items(Alignment::Center)
            )
            .padding([16, 28])
            .style(iced::theme::Container::Custom(Box::new(ItemStyle { mode: theme_mode }))),
            Space::with_width(12),
            iced::widget::container(
                column![
                    text(format!("{}", docker_state.containers.len()))
                        .size(32)
                        .style(iced::theme::Text::Color(colors.cosmic_accent)),
                    text("Total")
                        .size(12)
                        .style(iced::theme::Text::Color(colors.text_secondary)),
                ]
                .spacing(2)
                .align_items(Alignment::Center)
            )
            .padding([16, 28])
            .style(iced::theme::Container::Custom(Box::new(ItemStyle { mode: theme_mode }))),
        ]
        .spacing(0)
        .align_items(Alignment::Center);

        // Quick actions
        let quick_actions = column![
            text("Quick Actions")
                .size(14)
                .style(iced::theme::Text::Color(colors.text_primary)),
            Space::with_height(12),
            button(
                row![
                    icon_to_text(Bootstrap::StopFill)
                        .size(14.0)
                        .style(iced::theme::Text::Color(Color::WHITE)),
                    Space::with_width(8),
                    text("Stop All Containers").size(14)
                ]
                .spacing(0)
                .align_items(Alignment::Center),
            )
            .style(iced::theme::Button::Custom(Box::new(DangerButtonStyle {
                mode: theme_mode,
            })))
            .on_press_maybe(if running_count > 0 {
                Some(Message::DockerConfirmPrune("stop_all".to_string()))
            } else {
                None
            })
            .padding([12, 20])
            .width(Length::Fixed(220.0)),
        ]
        .spacing(0)
        .align_items(Alignment::Center);

        // Cleanup commands - simple buttons
        let cleanup_section = column![
            text("Cleanup")
                .size(14)
                .style(iced::theme::Text::Color(colors.text_primary)),
            Space::with_height(12),
            row![
                button(
                    row![
                        icon_to_text(Bootstrap::Image)
                            .size(13.0)
                            .style(iced::theme::Text::Color(Color::WHITE)),
                        Space::with_width(6),
                        text("Images").size(13)
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center),
                )
                .style(iced::theme::Button::Custom(Box::new(CommandButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerConfirmPrune("images".to_string()))
                .padding([10, 14]),
                Space::with_width(8),
                button(
                    row![
                        icon_to_text(Bootstrap::Database)
                            .size(13.0)
                            .style(iced::theme::Text::Color(Color::WHITE)),
                        Space::with_width(6),
                        text("Volumes").size(13)
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center),
                )
                .style(iced::theme::Button::Custom(Box::new(CommandButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerConfirmPrune("volumes".to_string()))
                .padding([10, 14]),
                Space::with_width(8),
                button(
                    row![
                        icon_to_text(Bootstrap::ExclamationTriangle)
                            .size(13.0)
                            .style(iced::theme::Text::Color(Color::WHITE)),
                        Space::with_width(6),
                        text("All").size(13)
                    ]
                    .spacing(0)
                    .align_items(Alignment::Center),
                )
                .style(iced::theme::Button::Custom(Box::new(DangerButtonStyle {
                    mode: theme_mode,
                })))
                .on_press(Message::DockerConfirmPrune("all".to_string()))
                .padding([10, 14]),
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        ]
        .spacing(0)
        .align_items(Alignment::Center);

        container(
            column![
                icon_to_text(Bootstrap::Box)
                    .size(48.0)
                    .style(iced::theme::Text::Color(colors.cosmic_accent)),
                Space::with_height(16),
                text("Docker Overview")
                    .size(20)
                    .style(iced::theme::Text::Color(colors.text_primary)),
                Space::with_height(4),
                text("Select a container from the list to manage")
                    .size(13)
                    .style(iced::theme::Text::Color(colors.text_disabled)),
                Space::with_height(24),
                stats_row,
                Space::with_height(24),
                quick_actions,
                Space::with_height(24),
                cleanup_section,
            ]
            .spacing(0)
            .align_items(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y()
        .into()
    };

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([12, 14])
        .style(iced::theme::Container::Custom(Box::new(CardStyle {
            mode: theme_mode,
        })))
        .into()
}

// ============== DATABASE TAB ==============

fn build_database_tab(_state: &AppState, theme_mode: ThemeMode) -> Element<'_, Message> {
    let colors = get_colors(theme_mode);

    container(
        column![
            container(
                icon_to_text(Bootstrap::DatabaseFill)
                    .size(64.0)
                    .style(iced::theme::Text::Color(Color::from_rgb(0.9, 0.5, 0.2)))
            )
            .width(Length::Fixed(120.0))
            .height(Length::Fixed(100.0))
            .center_x()
            .center_y()
            .style(iced::theme::Container::Custom(Box::new(ItemStyle {
                mode: theme_mode
            }))),
            Space::with_height(24),
            text("Database Management")
                .size(20)
                .style(iced::theme::Text::Color(colors.text_primary)),
            Space::with_height(8),
            text("Coming soon...")
                .size(13)
                .style(iced::theme::Text::Color(colors.text_secondary)),
        ]
        .spacing(0)
        .align_items(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x()
    .center_y()
    .style(iced::theme::Container::Custom(Box::new(CardStyle {
        mode: theme_mode,
    })))
    .into()
}

// ============== Custom Styles ==============

struct TabButtonStyle {
    mode: ThemeMode,
    is_active: bool,
}

impl iced::widget::button::StyleSheet for TabButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);

        let (bg, border_color, border_width) = if self.is_active {
            (colors.surface_elevated, colors.cosmic_accent, 1.5)
        } else {
            (colors.bg_secondary, colors.border_light, 1.0)
        };

        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(bg)),
            border: iced::Border {
                color: border_color,
                width: border_width,
                radius: 8.0.into(),
            },
            text_color: if self.is_active {
                colors.text_primary
            } else {
                colors.text_secondary
            },
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);

        if !self.is_active {
            appearance.background = Some(iced::Background::Color(colors.surface_hover));
            appearance.border.color = colors.cosmic_accent;
            appearance.text_color = colors.text_primary;
        }

        appearance
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.hovered(style)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.text_color = colors.text_disabled;
        appearance
    }
}

struct ProjectButtonStyle {
    mode: ThemeMode,
    is_selected: bool,
}

impl iced::widget::button::StyleSheet for ProjectButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);

        let bg = if self.is_selected {
            if self.mode == ThemeMode::Dark {
                Color::from_rgba(0.45, 0.65, 1.0, 0.15)
            } else {
                Color::from_rgba(0.4, 0.6, 1.0, 0.15)
            }
        } else {
            Color::TRANSPARENT
        };

        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(bg)),
            border: iced::Border {
                color: if self.is_selected {
                    colors.cosmic_accent
                } else {
                    Color::TRANSPARENT
                },
                width: if self.is_selected { 1.0 } else { 0.0 },
                radius: 6.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);

        if !self.is_selected {
            appearance.background = Some(iced::Background::Color(colors.bg_hover));
        }

        appearance
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.hovered(style)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }
}

struct TypeBadgeStyle {
    color: Color,
}

impl iced::widget::container::StyleSheet for TypeBadgeStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        iced::widget::container::Appearance {
            text_color: Some(Color::WHITE),
            background: Some(iced::Background::Color(self.color)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

struct StatusBadgeStyle {
    color: Color,
}

impl iced::widget::container::StyleSheet for StatusBadgeStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        iced::widget::container::Appearance {
            text_color: Some(Color::WHITE),
            background: Some(iced::Background::Color(self.color)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 10.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

struct CommandButtonStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for CommandButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.cosmic_accent)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.cosmic_blue));
        appearance
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.cosmic_accent_dark));
        appearance
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.bg_tertiary));
        appearance.text_color = colors.text_disabled;
        appearance
    }
}

struct TerminalStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for TerminalStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let bg = if self.mode == ThemeMode::Dark {
            Color::from_rgb(0.06, 0.06, 0.08)
        } else {
            Color::from_rgb(0.12, 0.12, 0.14)
        };

        iced::widget::container::Appearance {
            text_color: Some(Color::from_rgb(0.8, 0.8, 0.8)),
            background: Some(iced::Background::Color(bg)),
            border: iced::Border {
                color: Color::from_rgba(0.3, 0.3, 0.35, 0.5),
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

struct TerminalEditorStyle {
    mode: ThemeMode,
}

impl iced::widget::text_editor::StyleSheet for TerminalEditorStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::text_editor::Appearance {
        let bg = if self.mode == ThemeMode::Dark {
            Color::from_rgb(0.06, 0.06, 0.08)
        } else {
            Color::from_rgb(0.12, 0.12, 0.14)
        };

        iced::widget::text_editor::Appearance {
            background: iced::Background::Color(bg),
            border: iced::Border {
                color: Color::from_rgba(0.3, 0.3, 0.35, 0.5),
                width: 1.0,
                radius: 6.0.into(),
            },
        }
    }

    fn focused(&self, style: &Self::Style) -> iced::widget::text_editor::Appearance {
        self.active(style)
    }

    fn placeholder_color(&self, _style: &Self::Style) -> Color {
        Color::from_rgb(0.5, 0.5, 0.5)
    }

    fn value_color(&self, _style: &Self::Style) -> Color {
        Color::from_rgb(0.85, 0.85, 0.85)
    }

    fn disabled_color(&self, _style: &Self::Style) -> Color {
        Color::from_rgb(0.5, 0.5, 0.5)
    }

    fn selection_color(&self, _style: &Self::Style) -> Color {
        Color::from_rgba(0.4, 0.6, 1.0, 0.3)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::text_editor::Appearance {
        self.active(style)
    }
}

struct StopButtonStyle {
    mode: ThemeMode,
    is_active: bool,
}

impl iced::widget::button::StyleSheet for StopButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        // Always red when command is running
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.75, 0.2, 0.2))),
            border: iced::Border {
                color: Color::from_rgb(0.85, 0.25, 0.25),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.85, 0.25, 0.25))),
            border: iced::Border {
                color: Color::from_rgb(0.95, 0.35, 0.35),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.65, 0.15, 0.15))),
            border: iced::Border {
                color: Color::from_rgb(0.75, 0.2, 0.2),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }
}

// Small action button style for container list actions
struct SmallActionButtonStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for SmallActionButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_secondary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.surface_hover)),
            border: iced::Border {
                color: colors.cosmic_accent,
                width: 1.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.hovered(style)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }
}

// Icon-only action button - minimal, transparent background
struct IconActionButtonStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for IconActionButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::TRANSPARENT)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_secondary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.surface_hover)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::TRANSPARENT)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            text_color: colors.text_disabled,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }
}

// Environment variable row style
struct EnvVarRowStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for EnvVarRowStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::TRANSPARENT)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 3.0.into(),
            },
            text_color: Color::TRANSPARENT,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.surface_hover)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 3.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 3.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }
}

// Divider line style
struct DividerStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for DividerStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(colors.border_light)),
            border: iced::Border::default(),
            text_color: None,
            shadow: Default::default(),
        }
    }
}

// Stats container style
struct StatsContainerStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for StatsContainerStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                colors.cosmic_accent.r,
                colors.cosmic_accent.g,
                colors.cosmic_accent.b,
                0.1,
            ))),
            border: iced::Border {
                color: colors.cosmic_accent,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: None,
            shadow: Default::default(),
        }
    }
}

// Section container style
struct SectionStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for SectionStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: None,
            shadow: Default::default(),
        }
    }
}

// Accent bar for section headers
struct AccentBarStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for AccentBarStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(colors.cosmic_accent)),
            border: iced::Border {
                color: colors.cosmic_accent,
                width: 0.0,
                radius: 2.0.into(),
            },
            text_color: None,
            shadow: Default::default(),
        }
    }
}

// Tag style for labels
struct TagStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for TagStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(colors.surface_hover)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 3.0.into(),
            },
            text_color: None,
            shadow: Default::default(),
        }
    }
}

// Modal dialog container style
struct ModalDialogStyle {
    mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for ModalDialogStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            background: Some(iced::Background::Color(colors.bg_secondary)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 12.0.into(),
            },
            text_color: Some(colors.text_primary),
            shadow: iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 20.0,
            },
        }
    }
}

// Modal backdrop button style (semi-transparent overlay)
struct ModalBackdropStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for ModalBackdropStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.5))),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            text_color: Color::TRANSPARENT,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }
}

// Success button style (green)
struct SuccessButtonStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for SuccessButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.success)),
            border: iced::Border {
                color: colors.success,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.2, 0.7, 0.4))),
            border: iced::Border {
                color: Color::from_rgb(0.2, 0.8, 0.4),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.15, 0.5, 0.3))),
            border: iced::Border {
                color: Color::from_rgb(0.15, 0.6, 0.35),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: colors.text_disabled,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }
}

// Danger button style (red)
struct DangerButtonStyle {
    mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for DangerButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.75, 0.2, 0.2))),
            border: iced::Border {
                color: Color::from_rgb(0.85, 0.25, 0.25),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.85, 0.25, 0.25))),
            border: iced::Border {
                color: Color::from_rgb(0.95, 0.35, 0.35),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.65, 0.15, 0.15))),
            border: iced::Border {
                color: Color::from_rgb(0.75, 0.2, 0.2),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: colors.text_disabled,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }
}
