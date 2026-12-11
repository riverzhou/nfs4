int __usercall sub_48B720@<eax>(int a1@<eax>)
{
  int v1; // ecx
  unsigned int v2; // ecx
  int v3; // ecx
  int v5; // [esp+4h] [ebp-124h]
  int v6; // [esp+114h] [ebp-14h]
  const void *v8; // [esp+11Ch] [ebp-Ch]
  const void *v9; // [esp+120h] [ebp-8h]
  BOOL v10; // [esp+124h] [ebp-4h]

  v10 = dword_7C4BEC == 1;
  dword_728CD0 = a1;
  if ( dword_7C4BEC == 1 )
  {
    v8 = &unk_7C3DC8;
    v9 = &unk_7C3E28;
  }
  else
  {
    v8 = &unk_7C3D68;
    v9 = nullptr;
  }
  qmemcpy(&unk_728B3C, v8, 0x60u);
  if ( v9 != nullptr )
    qmemcpy(&unk_728B9C, v9, 0x60u);
  sub_487880();
  dword_728CC4 = v5 < 512;
  dword_728CC8 = sub_472EA0();
  dword_728CCC = sub_472EA0();
  if ( v10 )
  {
    dword_728B10 = 1;
    sub_48B890(40, a1);
    qmemcpy(&unk_728BFC, &dword_728B14, v2);
    v1 = 0;
  }
  dword_728B10 = 0;
  sub_48B890(v1, a1);
  v6 = sub_47EE80(v3, aMaineffects_1);
  if ( v10 )
    sprintf_(*(_DWORD *)(v6 + 88), aGnbg);
  else
    sprintf_(*(_DWORD *)(v6 + 88), aGbg2);
  sub_4AB490();
  return 0;
}
