int __thiscall sub_48F930(void *this)
{
  int v1; // edx
  int v2; // eax
  int v3; // ecx
  int v4; // ecx
  int v5; // ecx
  int v6; // eax
  int v8; // [esp+4h] [ebp-4h]
  int v9; // [esp+4h] [ebp-4h]

  v1 = dword_7C4BF4;
  *(_DWORD *)(dword_5B8078 + 28) = 0;
  if ( v1 == 1 || v1 == 2 )
    *(_DWORD *)(dword_5B8078 + 28) = aOpcars_0;
  v2 = sub_47EE80(this, aAssistsButton_1);
  sub_47EE80(v2, aAssists_2);
  sub_48FA30(v3, v3);
  v8 = sub_47EE80(v4, aPursuitModeSel);
  if ( v8 != 0 && dword_7C4BF4 == 3 )
  {
    v6 = sub_530080();
    v5 = v8;
    *(_DWORD *)(v8 + 20) = v6;
  }
  v9 = sub_47EE80(v5, aPursuitModeSel_0);
  if ( v9 != 0 && dword_7C4BF4 == 3 )
    *(_DWORD *)(v9 + 20) = sub_530080();
  return 0;
}
