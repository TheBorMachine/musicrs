use super::*;

impl App {
    pub(crate) fn draw_tree(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        // The panel grows with the open rows, up to a limit.
        let mut rows = 2usize;
        if self.open_wave {
            rows += 1;
        }
        if self.open_favourite {
            rows += 2;
            if self.open_playlists {
                rows += self.playlists.len();
            }
        }
        if self.open_albums {
            rows += 1 + self.albums.len();
        } else {
            rows += 1;
        }
        if self.open_artists {
            rows += 1 + self.artists.len();
        } else {
            rows += 1;
        }
        if self.open_podcasts {
            rows += 1 + self.podcasts.len();
        } else {
            rows += 1;
        }
        let panel_height = (34.0 + rows as f32 * 19.0).clamp(110.0, 340.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_height), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let inner = rect.shrink(5.0);
        ui.painter().text(
            egui::pos2(inner.left() + 2.0, inner.top() + 8.0),
            Align2::LEFT_CENTER,
            "YANDEX MUSIC",
            FontId::monospace(9.0),
            TEXT_DIM,
        );

        let body = Rect::from_min_max(egui::pos2(inner.left(), inner.top() + 16.0), inner.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body).id_salt("tree"));
        child.set_clip_rect(body);

        let mut select: Option<Node> = None;
        egui::ScrollArea::vertical()
            .id_salt("tree_scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;

                let (clicked, twist) = tree_row(ui, 0, "WAVE", false, Some(self.open_wave));
                if twist || clicked {
                    self.open_wave = !self.open_wave;
                }
                if self.open_wave {
                    let (clicked, _) = tree_row(ui, 1, "MY WAVE", self.node == Node::MyWave, None);
                    if clicked {
                        select = Some(Node::MyWave);
                    }
                }

                let (clicked, twist) =
                    tree_row(ui, 0, "FAVOURITE", false, Some(self.open_favourite));
                if twist || clicked {
                    self.open_favourite = !self.open_favourite;
                }
                if self.open_favourite {
                    let liked_label = if self.liked.is_empty() {
                        String::from("LIKED TRACKS")
                    } else {
                        format!("LIKED TRACKS ({})", self.liked.len())
                    };
                    let (clicked, _) =
                        tree_row(ui, 1, &liked_label, self.node == Node::Liked, None);
                    if clicked {
                        select = Some(Node::Liked);
                    }

                    let lists_label = if self.playlists.is_empty() {
                        String::from("PLAYLISTS")
                    } else {
                        format!("PLAYLISTS ({})", self.playlists.len())
                    };
                    let (clicked, twist) =
                        tree_row(ui, 1, &lists_label, false, Some(self.open_playlists));
                    if twist || clicked {
                        self.open_playlists = !self.open_playlists;
                    }
                    if self.open_playlists {
                        for playlist in &self.playlists {
                            let kind = playlist
                                .kind
                                .as_ref()
                                .map(|kind| kind.to_string())
                                .unwrap_or_default();
                            let selected = matches!(
                                &self.node,
                                Node::Playlist { kind: node_kind, .. } if *node_kind == kind
                            );
                            let label = format!(
                                "{} ({})",
                                shorten(&playlist.title, 16),
                                playlist.track_count.unwrap_or(0)
                            );
                            let (clicked, _) = tree_row(ui, 2, &label, selected, None);
                            if clicked {
                                select = Some(Node::Playlist {
                                    kind,
                                    title: playlist.title.clone(),
                                });
                            }
                        }
                    }
                }

                // Albums (liked albums)
                let albums_label = if self.albums.is_empty() {
                    String::from("ALBUMS")
                } else {
                    format!("ALBUMS ({})", self.albums.len())
                };
                let (clicked, twist) =
                    tree_row(ui, 0, &albums_label, false, Some(self.open_albums));
                if twist || clicked {
                    self.open_albums = !self.open_albums;
                }
                if self.open_albums {
                    for album in &self.albums {
                        let selected = matches!(
                            &self.node,
                            Node::Album { id, .. } if *id == album.id.to_string()
                        );
                        let label = format!(
                            "{} ({})",
                            shorten(&album.title, 16),
                            album.track_count.unwrap_or(0)
                        );
                        let (clicked, _) = tree_row(ui, 1, &label, selected, None);
                        if clicked {
                            select = Some(Node::Album {
                                id: album.id.to_string(),
                                title: album.title.clone(),
                            });
                        }
                    }
                    if self.albums.is_empty() {
                        empty_hint(ui, "NO ALBUMS");
                    }
                }

                // Artists (liked artists)
                let artists_label = if self.artists.is_empty() {
                    String::from("ARTISTS")
                } else {
                    format!("ARTISTS ({})", self.artists.len())
                };
                let (clicked, twist) =
                    tree_row(ui, 0, &artists_label, false, Some(self.open_artists));
                if twist || clicked {
                    self.open_artists = !self.open_artists;
                }
                if self.open_artists {
                    for artist in &self.artists {
                        let artist_id = artist.id.as_ref().map(|id| id.to_string()).unwrap_or_default();
                        let selected = matches!(
                            &self.node,
                            Node::Artist { id, .. } if *id == artist_id
                        );
                        let (clicked, _) =
                            tree_row(ui, 1, &shorten(&artist.name, 18), selected, None);
                        if clicked {
                            let artist_id = artist.id.as_ref().map(|id| id.to_string()).unwrap_or_default();
                            select = Some(Node::Artist {
                                id: artist_id,
                                name: artist.name.clone(),
                            });
                        }
                    }
                    if self.artists.is_empty() {
                        empty_hint(ui, "NO ARTISTS");
                    }
                }

                // Podcasts (landing podcasts as albums)
                let podcasts_label = if self.podcasts.is_empty() {
                    String::from("PODCASTS")
                } else {
                    format!("PODCASTS ({})", self.podcasts.len())
                };
                let (clicked, twist) =
                    tree_row(ui, 0, &podcasts_label, false, Some(self.open_podcasts));
                if twist || clicked {
                    self.open_podcasts = !self.open_podcasts;
                }
                if self.open_podcasts {
                    for album in &self.podcasts {
                        let selected = matches!(
                            &self.node,
                            Node::Podcast { id, .. } if *id == album.id.to_string()
                        );
                        let label = format!("{}", shorten(&album.title, 18));
                        let (clicked, _) = tree_row(ui, 1, &label, selected, None);
                        if clicked {
                            select = Some(Node::Podcast {
                                id: album.id.to_string(),
                                title: album.title.clone(),
                            });
                        }
                    }
                    if self.podcasts.is_empty() {
                        empty_hint(ui, "NO PODCASTS");
                    }
                }

                if self.liked.is_empty() && self.playlists.is_empty() && self.albums.is_empty()
                    && self.artists.is_empty() && self.podcasts.is_empty()
                {
                    empty_hint(ui, "LOADING LIBRARY...");
                }
            });

        if let Some(node) = select {
            self.select_node(node);
        }
    }

}
