import importlib.util
from pathlib import Path
import tempfile
import sys
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import unittest

spec = importlib.util.spec_from_file_location('sdk_check', Path(__file__).parents[2] / 'scripts/check_sdk_compatibility.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


class CompatibilityTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.sdk = self.root / 'src/sdk'
        self.dump = self.root / 'dump/DiffableCs'
        self.sdk.mkdir(parents=True)
        self.dump.mkdir(parents=True)
        (self.sdk / 'player.rs').write_text('method(class, "测试方法", 0);\n')
        (self.dump / 'Player.cs').write_text('internal bool 测试方法() { }\n')

    def test_existing_binding_is_accepted(self):
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])

    def test_renamed_game_method_rejects_stale_sdk(self):
        (self.dump / 'Player.cs').write_text('internal bool 更新方法() { }\n')
        errors = checker.check_symbols(self.sdk, self.dump)
        self.assertEqual(len(errors), 1)
        self.assertIn('player.rs:1', errors[0])
        self.assertIn('测试方法', errors[0])

    def test_method_in_wrong_class_does_not_satisfy_contract(self):
        contract = dict(role='animation', source='src/sdk/player.rs', dump='Player.cs',
                        member='测试方法', declaration='internal bool 测试方法() { }')
        self.assertEqual(checker.check_contracts(self.root, [contract]), [])
        (self.dump / 'Player.cs').write_text('internal bool 更新方法() { }\n')
        (self.dump / 'Unrelated.cs').write_text(contract['declaration'])
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])
        self.assertEqual(len(checker.check_contracts(self.root, [contract])), 1)

    def test_changed_return_type_rejects_same_named_method(self):
        contract = dict(role='animation', source='src/sdk/player.rs', dump='Player.cs',
                        member='测试方法', declaration='internal bool 测试方法() { }')
        (self.dump / 'Player.cs').write_text('internal float 测试方法() { }\n')
        self.assertEqual(len(checker.check_contracts(self.root, [contract])), 1)

    def test_empty_namespace_does_not_hide_the_following_class_name(self):
        (self.sdk / 'player.rs').write_text('class_from_name(image, "", "测试类型");\n')
        errors = checker.check_symbols(self.sdk, self.dump)
        self.assertEqual(len(errors), 1)
        self.assertIn('测试类型', errors[0])
        (self.dump / 'Type.cs').write_text('internal class 测试类型 { }\n')
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])

    def test_qualified_type_requires_its_declaring_namespace(self):
        (self.sdk / 'player.rs').write_text(
            'method_with_signature(class, "Find", &["PGCompany.Gui.测试类型"]);\n'
        )
        path = self.dump / 'Type.cs'
        path.write_text('namespace Other;\ninternal class 测试类型 { }\n')
        self.assertEqual(len(checker.check_symbols(self.sdk, self.dump)), 1)
        path.write_text('namespace PGCompany.Gui;\ninternal class 测试类型 { }\n')
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])

    def test_diagnostic_text_is_not_treated_as_a_managed_binding(self):
        (self.sdk / 'player.rs').write_text(
            'record_event(|| "[sdk] binding missing: 测试方法".into());\\n'
        )
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])

    def test_binding_string_inside_nested_call_is_checked(self):
        (self.sdk / 'player.rs').write_text(
            'method_with_signature(class, "Find", &["测试方法"]);\\n'
        )
        self.assertEqual(checker.check_symbols(self.sdk, self.dump), [])

    def test_missing_declaring_type_is_reported_without_crashing(self):
        contract = dict(role='animation', source='src/sdk/player.rs', dump='Removed.cs',
                        member='测试方法', declaration='internal bool 测试方法() { }')
        errors = checker.check_contracts(self.root, [contract])
        self.assertEqual(len(errors), 1)
        self.assertIn('declaring type is absent', errors[0])

    def test_finding_summary_counts_categories(self):
        summary = checker.format_finding_summary(
            ['a.rs:1: managed symbol absent from current dump: foo',
             'b.rs:2: managed symbol absent from current dump: bar'],
            ['c.cs: role declaring type is absent from current dump',
             'd.cs: role declaring type/signature differs from its verified contract'],
            ['PG3D-SDK revision does not match'],
        )
        self.assertEqual(
            summary,
            'Summary: 5 findings (2 absent symbols, 1 contract diff, 1 absent declaring type, 1 revision mismatch)',
        )


    def test_layout_assumption_must_be_declared(self):
        source = self.root / 'src/il2cpp/mod.rs'
        source.parent.mkdir(parents=True)
        source.write_text('let data = array as usize + 0x20;\\n')
        assumptions = [dict(source='src/il2cpp/mod.rs',
                            expression='array as usize + 0x20', id='array-vector')]
        self.assertEqual(checker.check_layout_assumptions(self.root, assumptions), [])
        source.write_text('let data = array as usize + 0x24;\\n')
        errors = checker.check_layout_assumptions(self.root, assumptions)
        self.assertTrue(any('unregistered hardcoded object/layout offset' in error for error in errors))
        self.assertTrue(any('declared runtime layout assumption changed' in error for error in errors))

    def test_sdk_checkout_requires_exact_commit_and_clean_tree(self):
        commit = 'a' * 40
        responses = [
            checker.subprocess.CompletedProcess([], 0, stdout=commit + '\\n', stderr=''),
            checker.subprocess.CompletedProcess([], 0, stdout='', stderr=''),
        ]
        with patch.object(checker.subprocess, 'run', side_effect=responses):
            self.assertEqual(checker.check_sdk_checkout(self.root, commit), [])

    def test_sdk_checkout_rejects_wrong_commit_and_dirty_tree(self):
        expected = 'a' * 40
        actual = 'b' * 40
        responses = [
            checker.subprocess.CompletedProcess([], 0, stdout=actual + '\\n', stderr=''),
            checker.subprocess.CompletedProcess([], 0, stdout=' M revision.json\\n', stderr=''),
        ]
        with patch.object(checker.subprocess, 'run', side_effect=responses):
            errors = checker.check_sdk_checkout(self.root, expected)
        self.assertEqual(len(errors), 2)
        self.assertIn('expected SDK commit', errors[0])
        self.assertIn('modified tracked files', errors[1])



if __name__ == '__main__':
    unittest.main()
