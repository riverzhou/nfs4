int __thiscall sub_48FE10(void *this)
{
  int v1; // edx
  int v2; // eax
  int v3; // ecx

  v1 = dword_7C4BF4;
  *(_DWORD *)(dword_5B8120 + 28) = 0;
  if ( v1 == 1 || v1 == 2 )
    *(_DWORD *)(dword_5B8120 + 28) = aOpcars_1;
  v2 = sub_47EE80(this, aAssistsButton_3);
  sub_47EE80(v2, aAssists_4);
  sub_48FA30(v3, v3);
  return 0;
}
