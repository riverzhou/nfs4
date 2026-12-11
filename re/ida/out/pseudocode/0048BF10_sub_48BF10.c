int __usercall sub_48BF10@<eax>(int a1@<eax>, int a2@<ecx>)
{
  int v2; // eax
  void *v5; // [esp+8h] [ebp-Ch]
  void *v6; // [esp+Ch] [ebp-8h]
  BOOL v7; // [esp+10h] [ebp-4h]

  v7 = dword_7C4BEC == 1;
  v2 = sub_47EE80(a2, aMaineffects_2);
  sprintf_(*(_DWORD *)(v2 + 88), aMinh);
  if ( dword_68DB34[70 * (*(int *)(a1 + 22) >> 16) + 70 * (*(int *)(a1 + 24) >> 16)] == 6 && sub_47ED80() != 0 )
  {
    if ( v7 )
    {
      v5 = &unk_7C3DC8;
      v6 = &unk_7C3E28;
    }
    else
    {
      v5 = &unk_7C3D68;
      v6 = nullptr;
    }
    qmemcpy(v5, unk_728B3C, 96);
    if ( v6 != nullptr )
      qmemcpy(v6, unk_728B9C, 96);
  }
  else
  {
    sub_48C020();
  }
  return 0;
}
