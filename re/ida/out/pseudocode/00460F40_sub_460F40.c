int __usercall sub_460F40@<eax>(int a1@<eax>)
{
  int v1; // ecx
  int v4; // [esp+Ch] [ebp-Ch]
  int v5; // [esp+10h] [ebp-8h] BYREF

  sub_54C0B0(&v5);
  v4 = sub_545990();
  sub_548660(v1, v4);
  sub_4EF280();
  *(_DWORD *)(v4 + 7992) = *(_DWORD *)(*(_DWORD *)(a1 + 1100) + 7992);
  return v4;
}
