int __usercall sub_465380@<eax>(int a1@<eax>)
{
  int v3; // [esp+4h] [ebp-8h] BYREF

  sub_492520();
  sscanf_(*(_DWORD *)(a1 + 24), "BT%d", &v3);
  dword_7C4CE0 = v3 + 1;
  dword_68AB08 = v3;
  return 18;
}
