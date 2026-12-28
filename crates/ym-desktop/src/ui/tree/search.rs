use super::*;

impl App {
    /// Search results as compact collapsible folder groups, using the same rows
    /// as the library tree. Entity groups start closed so all groups stay visible.
    pub(super) fn draw_search_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let Some(results) = self.search_results.as_ref() else {
            return;
        };
        let label = format!(
            "SEARCH: {} · P{}",
            shorten(&results.query, 14),
            results.page
        );
        let mut open = results.open;
        let mut open_artists = results.open_artists;
        let mut open_albums = results.open_albums;
        let mut open_playlists = results.open_playlists;
        let mut open_podcasts = results.open_podcasts;

        let (clicked, twist) = tree_row(
            ui,
            0,
            &label,
            matches!(self.node, Node::SearchTracks | Node::SearchEpisodes) && !open,
            Some(open),
            "Open or close search results",
        );
        if twist || clicked {
            open = !open;
        }

        if open {
            let (clicked, _) = tree_row(
                ui,
                1,
                &format!("TRACKS ({})", results.tracks.len()),
                self.node == Node::SearchTracks,
                None,
                "Show matching tracks",
            );
            if clicked {
                *select = Some(Node::SearchTracks);
            }

            let artists_label = format!("ARTISTS ({})", results.artists.len());
            let (clicked, twist) = tree_row(
                ui,
                1,
                &artists_label,
                false,
                Some(open_artists),
                "Open or close matching artists",
            );
            if twist || clicked {
                open_artists = !open_artists;
            }
            if open_artists {
                for artist in &results.artists {
                    let id = artist
                        .id
                        .as_ref()
                        .map(|id| id.to_string())
                        .unwrap_or_default();
                    let selected =
                        matches!(&self.node, Node::Artist { id: node_id, .. } if *node_id == id);
                    let (clicked, _) = tree_row(
                        ui,
                        2,
                        &shorten(&artist.name, 18),
                        selected,
                        None,
                        "Show tracks by this artist",
                    );
                    if clicked {
                        *select = Some(Node::Artist {
                            id,
                            name: artist.name.clone(),
                        });
                    }
                }
                if results.artists.is_empty() {
                    empty_hint(ui, "NO ARTISTS");
                }
            }

            let albums_label = format!("ALBUMS ({})", results.albums.len());
            let (clicked, twist) = tree_row(
                ui,
                1,
                &albums_label,
                false,
                Some(open_albums),
                "Open or close matching albums",
            );
            if twist || clicked {
                open_albums = !open_albums;
            }
            if open_albums {
                for album in &results.albums {
                    let id = album.id.to_string();
                    let selected =
                        matches!(&self.node, Node::Album { id: node_id, .. } if *node_id == id);
                    let label = format!(
                        "{} ({})",
                        shorten(&album.title, 16),
                        album.track_count.unwrap_or(0)
                    );
                    let (clicked, _) = tree_row(ui, 2, &label, selected, None, "Open album");
                    if clicked {
                        *select = Some(Node::Album {
                            id,
                            title: album.title.clone(),
                        });
                    }
                }
                if results.albums.is_empty() {
                    empty_hint(ui, "NO ALBUMS");
                }
            }

            let playlists_label = format!("PLAYLISTS ({})", results.playlists.len());
            let (clicked, twist) = tree_row(
                ui,
                1,
                &playlists_label,
                false,
                Some(open_playlists),
                "Open or close matching playlists",
            );
            if twist || clicked {
                open_playlists = !open_playlists;
            }
            if open_playlists {
                for playlist in &results.playlists {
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
                    let (clicked, _) = tree_row(ui, 2, &label, selected, None, "Open playlist");
                    if clicked {
                        *select = Some(Node::Playlist {
                            kind,
                            title: playlist.title.clone(),
                        });
                    }
                }
                if results.playlists.is_empty() {
                    empty_hint(ui, "NO PLAYLISTS");
                }
            }

            let podcasts_label = format!("PODCASTS ({})", results.podcasts.len());
            let (clicked, twist) = tree_row(
                ui,
                1,
                &podcasts_label,
                false,
                Some(open_podcasts),
                "Open or close matching podcasts",
            );
            if twist || clicked {
                open_podcasts = !open_podcasts;
            }
            if open_podcasts {
                for podcast in &results.podcasts {
                    let id = podcast.id.to_string();
                    let selected =
                        matches!(&self.node, Node::Podcast { id: node_id, .. } if *node_id == id);
                    let (clicked, _) = tree_row(
                        ui,
                        2,
                        &shorten(&podcast.title, 18),
                        selected,
                        None,
                        "Open podcast",
                    );
                    if clicked {
                        *select = Some(Node::Podcast {
                            id,
                            title: podcast.title.clone(),
                        });
                    }
                }
                if results.podcasts.is_empty() {
                    empty_hint(ui, "NO PODCASTS");
                }
            }

            let (clicked, _) = tree_row(
                ui,
                1,
                &format!("EPISODES ({})", results.episodes.len()),
                self.node == Node::SearchEpisodes,
                None,
                "Show matching podcast episodes",
            );
            if clicked {
                *select = Some(Node::SearchEpisodes);
            }
        }

        if let Some(results) = self.search_results.as_mut() {
            results.open = open;
            results.open_artists = open_artists;
            results.open_albums = open_albums;
            results.open_playlists = open_playlists;
            results.open_podcasts = open_podcasts;
        }
    }
}
