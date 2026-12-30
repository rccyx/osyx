#include "config/web.hpp"

#include "settings/table.hpp"

#include <QChar>
#include <QFileInfo>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <ryx/result.hpp>

namespace launcher::config {
namespace {

using osyx::settings::text;

bool _has_controls(const QString& value)
{
  static const QRegularExpression controls(QStringLiteral(R"([\x00-\x1f\x7f])"));
  return controls.match(value).hasMatch();
}

ryx::Result<void, QString> _check_browser(const QString& browser)
{
  static const QStringList hosts{"google-chrome",
                                 "google-chrome-stable",
                                 "google-chrome-beta",
                                 "google-chrome-unstable",
                                 "chromium",
                                 "chromium-browser",
                                 "brave-browser",
                                 "brave-browser-stable",
                                 "brave"};
  if (!filled(browser) || browser.endsWith(QChar('/')) ||
      (browser.contains(QChar('/')) && !browser.startsWith(QChar('/'))) ||
      !hosts.contains(QFileInfo(browser).fileName()))
  {
    return ryx::err(QStringLiteral("unsupported web browser executable"));
  }
  return ryx::ok();
}

ryx::Result<void, QString> _check_profile(const QString& profile)
{
  if (!filled(profile) || profile != profile.trimmed() || profile == "." ||
      profile == ".." || profile.contains(QChar('/')) ||
      profile.contains(QChar('\\')) || _has_controls(profile))
  {
    return ryx::err(QStringLiteral("profile must be a browser directory name"));
  }
  return ryx::ok();
}

ryx::Result<void, QString> _check_url(const QString& url)
{
  static const QRegularExpression http(
      QStringLiteral(R"(\Ahttps?://[^/?#\s]+(?:[/?#]\S*)?\z)"),
      QRegularExpression::CaseInsensitiveOption |
          QRegularExpression::UseUnicodePropertiesOption);
  if (!filled(url) || _has_controls(url) || !http.match(url).hasMatch()) {
    return ryx::err(QStringLiteral("url must be an HTTP(S) URL"));
  }
  const QUrl address(url, QUrl::StrictMode);
  if (!address.isValid() || address.host().isEmpty()) {
    return ryx::err(QStringLiteral("url must contain a valid host and port"));
  }
  return ryx::ok();
}

}

bool filled(const QString& value)
{
  return !value.trimmed().isEmpty() && !value.contains(QChar::Null);
}

ryx::Result<QStringList, QString> web_command(const toml::table& table)
{
  const auto browser = text(table["browser"]);
  const auto profile = text(table["profile"]);
  const auto url = text(table["url"]);
  return _check_browser(browser)
      .and_then([&profile] { return _check_profile(profile); })
      .and_then([&url] { return _check_url(url); })
      .transform([&] {
        return QStringList{browser, "--profile-directory=" + profile,
                           "--app=" + url};
      });
}

}
