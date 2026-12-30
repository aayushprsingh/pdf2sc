"""Tests of text_only.py with a made-up repository, and of its list and the workflows of this one."""
import pathlib, re, subprocess, tempfile
import text_only

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ("README.md", "docs/format.md", "docs/old-us-sheets.md", "plugin/CHANGELOG.md", "web/page/app.js")


def git(folder, *args):
    who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"]
    return subprocess.run(["git", *who, *args], cwd=folder, check=True, capture_output=True, text=True).stdout.strip()


def commit(folder):
    git(folder, "add", "-A")
    git(folder, "commit", "-q", "-m", "x")
    return git(folder, "rev-parse", "HEAD")


def write(folder, *names):
    for name in names:
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        with open(folder / name, "a", encoding="utf-8") as file:
            file.write(f"one more line of {name}\n")


def begin(folder):
    git(folder, "init", "-q", "-b", "main")
    write(folder, *FILES)
    return commit(folder)


def test_changes(root):
    first = begin(root)

    def says(change):
        git(root, "checkout", "-q", "--detach", first)
        change()
        new = commit(root)
        got = [text_only.text_only(event, first, new, root)[0] for event in ("pull_request", "push")]
        assert got[0] == got[1], got
        assert not text_only.text_only("workflow_dispatch", first, new, root)[0], "a release runs everything"
        return got[0]

    assert says(lambda: write(root, "README.md"))
    assert says(lambda: write(root, "README.md", "docs/format.md", "docs/decisions/1-new.md"))
    assert says(lambda: (root / "docs/format.md").unlink())
    assert says(lambda: write(root, "docs/decisions/x.md") or git(root, "mv", "docs/format.md", "docs/decisions/2-moved.md"))
    assert not says(lambda: write(root, "README.md", "web/page/app.js")), "text and code"
    assert not says(lambda: (root / "web/page/app.js").unlink()), "a deleted file"
    assert not says(lambda: git(root, "mv", "web/page/app.js", "docs/app.js")), "a renamed file"
    assert not says(lambda: git(root, "mv", "web/page/app.js", "docs/send.md")), "a renamed file, by its old name"
    assert not says(lambda: git(root, "mv", "README.md", "web/page/README.md")), "a renamed file, by its new name"
    for name in ("docs/old-us-sheets.md", "plugin/CHANGELOG.md", "tests/old-us-sheets/README.md"):
        assert not says(lambda: write(root, "README.md", name)), f"{name} is read"
    for name in ("docs/new.md", "docs/decisions/a/b.md", "docs/decisions/a.png", "web/page/new.md", "docs/decisions/a\nb.md"):
        assert not says(lambda: write(root, name)), f"{name!r} is not on the list"


def test_main_goes_on(root):
    """A pull request is compared with the commit where it left main, a push with the commit before it."""
    first = begin(root)
    write(root, "web/page/app.js")
    main = commit(root)
    git(root, "checkout", "-q", "--detach", first)
    write(root, "README.md")
    branch = commit(root)
    assert text_only.text_only("pull_request", main, branch, root)[0]
    assert not text_only.text_only("push", main, branch, root)[0], "such a push takes the code of main back"


def test_doubt(root):
    first = begin(root)
    write(root, "README.md")
    new = commit(root)
    assert text_only.text_only("push", first, new, root)[0]
    # A first commit, a commit that is not there, no commit, another word, and no change at all.
    for old in ("0" * 40, "1" * 40, "", "main", "--help", new):
        for event in ("push", "pull_request"):
            assert not text_only.text_only(event, old, new, root)[0], (event, old)
    assert not text_only.text_only("", first, new, root)[0]
    assert not text_only.text_only("push", first, new, root / "none")[0]


def test_list(_):
    missing = [name for name in text_only.TEXT if not (ROOT / name).is_file()]
    assert not missing, f"gone, so take it off the list: {missing}"


def test_workflows(_):
    """Each job but `rules` asks whether only text is changed, or waits for the job `pack` or `reader`, which ask."""
    for file in ("ci.yml", "pages.yml"):
        text = (ROOT / ".github/workflows" / file).read_text(encoding="utf-8").split("\njobs:\n")[1]
        parts = re.split(r"^  (\w+):\n", text, flags=re.M)
        jobs = dict(zip(parts[1::2], parts[2::2]))
        assert "    uses: ./.github/workflows/changes.yml\n" in jobs.pop("changes")
        assert "needs:" not in jobs.pop("rules", ""), "rules always runs"
        for name, job in jobs.items():
            assert "needs.changes.outputs.text_only" in job or "    needs: pack\n" in job or "    needs: reader\n" in job, f"{file}: {name} does not ask"


def test_pages_gate(_):
    """The required build stays red for failure, cancellation or missing page tests (#328)."""
    pages = (ROOT / ".github/workflows/pages.yml").read_text(encoding="utf-8")
    gate = pages.split("\n  build:\n")[1].split("\n  publish:\n")[0]
    assert "if: ${{ always() }}" in gate and "needs: [changes, page]" in gate
    assert "RESULT: ${{ needs.changes.result }} ${{ needs.page.result }}" in gate
    assert "RIGHT: success ${{ needs.changes.outputs.text_only == 'true' && 'skipped' || 'success' }}" in gate
    shell = gate.split("        run: |\n")[1]
    shell = "\n".join(line[10:] for line in shell.splitlines() if line.startswith("          "))
    for changed in ("true", "false"):
        right = "success " + ("skipped" if changed == "true" else "success")
        for changes in ("success", "failure", "cancelled", "skipped"):
            for page in ("success", "failure", "cancelled", "skipped"):
                result = changes + " " + page
                done = subprocess.run(["sh", "-c", shell], env={"RESULT": result, "RIGHT": right}, capture_output=True)
                assert (done.returncode == 0) == (result == right), (changed, result)
    assert "format('pages-pull-{0}', github.event.pull_request.number) || format('pages-run-{0}', github.run_id)" in pages
    assert "cancel-in-progress: ${{ github.event_name == 'pull_request' }}" in pages
    tests = (ROOT / ".github/workflows/page-tests.yml").read_text(encoding="utf-8")
    jobs = re.findall(r"^  ([a-z]+):$", tests.split("\njobs:\n")[1], re.M)
    assert jobs == ["build", "moved", "chrome", "browsers"], "account for each job in the required check"
    assert tests.count("    needs: build\n") == 2
    assert "part: [1, 2, 3, 4]" in tests
    assert "continue-on-error" not in tests and "fail-fast: false" in tests
    assert "permissions: {contents: read}" in tests and "secrets." not in tests


if __name__ == "__main__":
    for test in (test_changes, test_main_goes_on, test_doubt, test_list, test_workflows, test_pages_gate):
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
    print("test_text_only: ok")
