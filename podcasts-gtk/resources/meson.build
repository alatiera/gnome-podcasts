subdir('icons')

desktop_conf = configuration_data()
desktop_conf.set('icon', application_id)
desktop_file = i18n.merge_file (
  type: 'desktop',
  input: configure_file(
    input: files('org.gnome.Podcasts.desktop.in.in'),
    output: 'org.gnome.Podcasts.desktop.in',
    configuration: desktop_conf
  ),
  output: '@0@.desktop'.format(application_id),
  po_dir: podir,
  install: true,
  install_dir: join_paths (datadir, 'applications')
)
desktop_file_validate = find_program('desktop-file-validate', required: false)
if desktop_file_validate.found()
  test(
    'validate-desktop',
    desktop_file_validate,
    args: [
      desktop_file.full_path()
    ]
  )
endif

blueprints = custom_target('blueprints',
  input: files(
    'gtk/chapters.blp',
    'gtk/discovery_found_podcast.blp',
    'gtk/discovery_page.blp',
    'gtk/discovery_search_results.blp',
    'gtk/empty_show.blp',
    'gtk/empty_view.blp',
    'gtk/episode_description.blp',
    'gtk/episode_menu.blp',
    'gtk/episode_widget.blp',
    'gtk/filter_menu.blp',
    'gtk/home_episode_list.blp',
    'gtk/home_view.blp',
    'gtk/player_big.blp',
    'gtk/player_rate.blp',
    'gtk/player_small.blp',
    'gtk/player_wrapper.blp',
    'gtk/queue_view.blp',
    'gtk/read_more_label.blp',
    'gtk/secondary_menu.blp',
    'gtk/sheet_base.blp',
    'gtk/sheet_description.blp',
    'gtk/sheet_player.blp',
    'gtk/shortcuts-dialog.blp',
    'gtk/shows_view.blp',
    'gtk/show_menu.blp',
    'gtk/show_widget.blp',
    'gtk/sync_preferences.blp',
    'gtk/window.blp',
  ),
  output: '.',
  command: [find_program('blueprint-compiler'), 'batch-compile', '--minify', '@OUTPUT@', '@CURRENT_SOURCE_DIR@', '@INPUT@'],
)

metainfo_conf = configuration_data()
metainfo_conf.set('appid', application_id)
metainfo_file = i18n.merge_file (
  input: configure_file(
    input: files('org.gnome.Podcasts.metainfo.xml.in.in'),
    output: 'org.gnome.Podcasts.metainfo.xml.in',
    configuration: metainfo_conf
  ),
  output: '@0@.metainfo.xml'.format(application_id),
  po_dir: podir,
  install: true,
  install_dir: join_paths (datadir, 'metainfo')
)
appstreamcli = find_program('appstreamcli', required: false)
if appstreamcli.found()
  test(
    'validate-metainfo', appstreamcli,
    args: [
      'validate', '--no-net', '--explain', metainfo_file.full_path()
    ]
  )
endif

configure_file(
  input: 'org.gnome.Podcasts.gschema.xml.in',
  output: 'org.gnome.Podcasts.gschema.xml',
  configuration: podcasts_conf,
  install: true,
  install_dir: join_paths(datadir, 'glib-2.0', 'schemas')
)

configure_file(
  input: 'org.gnome.Podcasts.service.in',
  output: '@0@.service'.format(application_id),
  configuration: podcasts_conf,
  install_dir: join_paths(datadir,'dbus-1', 'services')
)

podcasts_resources = gnome.compile_resources(
  'resources',
  'resources.xml',
  gresource_bundle: true,
  dependencies: blueprints,
  source_dir: meson.current_build_dir()
)[0]

# Validating schemas
test('Validate schema file', gschemas,
  args: ['--strict', '--dry-run', meson.current_source_dir()]
)
